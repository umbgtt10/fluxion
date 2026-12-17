// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_core::cancellation_token::CancellationToken;
use fluxion_rx::exec::subscribe_latest::subscribe_latest_ext::SubscribeLatestExt;
use fluxion_test_utils::sequenced::Sequenced;
use fluxion_test_utils::test_data::TestData;
use futures::channel::mpsc::unbounded;
use futures::lock::Mutex as FutureMutex;
use futures::poll;
use futures::stream::iter;
use std::convert::Infallible;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::sync::Mutex as StdMutex;
use std::task::Poll;
use tokio::spawn;
use tokio::task::yield_now;
use tokio_stream::StreamExt as _;

#[derive(Debug, thiserror::Error)]
#[error("Test error: {0}")]
struct TestError(String);

impl TestError {
    fn new(msg: impl Into<String>) -> Self {
        Self(msg.into())
    }
}

#[tokio::test]
async fn subscribe_latest_cancelled_with_an_item_queued_returns() {
    // Arrange
    let token = CancellationToken::new();
    let mut subscription = Box::pin(iter(vec![1, 2]).subscribe_latest(
        |_item: i32, _token: CancellationToken| async { Ok::<(), Infallible>(()) },
        |_error: Infallible| {},
        Some(token.clone()),
    ));
    let first_poll = poll!(subscription.as_mut());

    // Act
    token.cancel();
    let result = match first_poll {
        Poll::Ready(result) => result,
        Poll::Pending => subscription.await,
    };

    // Assert
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_subscribe_latest_error_aggregation_with_callback() -> Result<()> {
    // Arrange
    let (tx, rx) = unbounded::<Sequenced<TestData>>();
    let stream = rx;
    let stream = stream.map(|timestamped| timestamped.into_inner());
    let (notify_tx, mut notify_rx) = unbounded();
    let errors = Arc::new(StdMutex::new(Vec::new()));
    let errors_clone = errors.clone();

    let func = {
        let notify_tx = notify_tx.clone();
        move |item: TestData, _ctx: CancellationToken| {
            let notify_tx = notify_tx.clone();
            async move {
                let _ = notify_tx.unbounded_send(());
                if matches!(&item, TestData::Animal(_)) {
                    Err(TestError::new(format!("Animals not allowed: {:?}", item)))
                } else {
                    Ok(())
                }
            }
        }
    };

    let task_handle = spawn({
        async move {
            stream
                .subscribe_latest(
                    func,
                    move |err| {
                        errors_clone.lock().unwrap().push(err.to_string());
                    },
                    None,
                )
                .await
        }
    });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    notify_rx.next().await.unwrap();

    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    notify_rx.next().await.unwrap();

    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    notify_rx.next().await.unwrap();

    tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;
    notify_rx.next().await.unwrap();

    drop(tx);

    // Assert
    let result = task_handle.await.unwrap();
    assert!(result.is_ok());

    let collected_errors = errors.lock().unwrap();
    assert_eq!(collected_errors.len(), 2);

    Ok(())
}

#[tokio::test]
async fn test_subscribe_latest_high_volume() -> Result<()> {
    // Arrange
    let collected_items = Arc::new(FutureMutex::new(Vec::new()));
    let collected_items_clone = collected_items.clone();
    let (notify_tx, mut notify_rx) = unbounded();

    let (gate_tx, gate_rx) = unbounded::<()>();
    let gate_rx_shared = Arc::new(FutureMutex::new(Some(gate_rx)));

    let (start_tx, mut start_rx) = unbounded::<()>();
    let start_tx_shared = Arc::new(FutureMutex::new(Some(start_tx)));

    let enqueue_count = Arc::new(AtomicUsize::new(0));
    let enqueue_count_clone = enqueue_count.clone();

    let (tx, rx) = unbounded::<Sequenced<TestData>>();
    let stream = rx;

    let stream = stream.map(move |timestamped| {
        enqueue_count_clone.fetch_add(1, Ordering::SeqCst);
        timestamped.into_inner()
    });

    let func = {
        let collected_items = collected_items_clone.clone();
        let notify_tx = notify_tx.clone();
        let gate_rx_shared = gate_rx_shared.clone();
        let start_tx_shared = start_tx_shared.clone();
        move |item, _| {
            let collected_items = collected_items.clone();
            let notify_tx = notify_tx.clone();
            let gate_rx_shared = gate_rx_shared.clone();
            let start_tx_shared = start_tx_shared.clone();
            async move {
                if let Some(tx) = start_tx_shared.lock().await.take() {
                    let _ = tx.unbounded_send(());
                }

                if let Some(mut rx) = gate_rx_shared.lock().await.take() {
                    let _ = rx.next().await;
                }

                collected_items.lock().await.push(item);
                let _ = notify_tx.unbounded_send(());
                Ok::<(), TestError>(())
            }
        }
    };

    let error_callback = |_err: TestError| {
        eprintln!("Unexpected error");
    };

    spawn({
        async move {
            stream
                .subscribe_latest(func, error_callback, None)
                .await
                .expect("subscribe_latest should succeed");
        }
    });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    start_rx.next().await.expect("first processing started");

    let total_flood = 500;
    for _ in 0..total_flood {
        tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    }
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    let expected_enqueue_count = 1 + total_flood + 1;
    while enqueue_count.load(Ordering::SeqCst) < expected_enqueue_count {
        yield_now().await;
    }

    let _ = gate_tx.unbounded_send(());

    notify_rx
        .next()
        .await
        .expect("first item completed (Alice)");
    notify_rx.next().await.expect("second item completed (Bob)");

    // Assert
    let processed = collected_items.lock().await;
    assert_eq!(processed.len(), 2);
    assert_eq!(processed[0], TestData::person_alice());
    assert_eq!(processed[1], TestData::person_bob());
    drop(processed);

    Ok(())
}

#[tokio::test]
async fn test_subscribe_latest_no_skipping_no_error_no_cancellation() -> Result<()> {
    // Arrange
    let collected_items = Arc::new(FutureMutex::new(Vec::new()));
    let collected_items_clone = collected_items.clone();
    let (notify_tx, mut notify_rx) = unbounded();

    let (tx, rx) = unbounded::<Sequenced<TestData>>();
    let stream = rx;
    let stream = stream.map(|timestamped| timestamped.into_inner());

    let func = {
        let collected_items = collected_items_clone.clone();
        let notify_tx = notify_tx.clone();
        move |item, _| {
            let collected_items = collected_items.clone();
            let notify_tx = notify_tx.clone();
            async move {
                collected_items.lock().await.push(item);
                let _ = notify_tx.unbounded_send(());
                Ok::<(), TestError>(())
            }
        }
    };

    let error_callback = |err: TestError| {
        eprintln!("Error occurred: {err:?}");
    };

    spawn({
        async move {
            stream
                .subscribe_latest(func, error_callback, None)
                .await
                .expect("subscribe_latest should succeed");
        }
    });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    notify_rx.next().await.unwrap();

    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    notify_rx.next().await.unwrap();

    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;
    notify_rx.next().await.unwrap();

    tx.unbounded_send(Sequenced::new(TestData::person_diane()))?;
    notify_rx.next().await.unwrap();

    tx.unbounded_send(Sequenced::new(TestData::person_dave()))?;
    notify_rx.next().await.unwrap();

    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    notify_rx.next().await.unwrap();

    tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;
    notify_rx.next().await.unwrap();

    tx.unbounded_send(Sequenced::new(TestData::animal_ant()))?;
    notify_rx.next().await.unwrap();

    tx.unbounded_send(Sequenced::new(TestData::animal_spider()))?;
    notify_rx.next().await.unwrap();

    tx.unbounded_send(Sequenced::new(TestData::plant_rose()))?;
    notify_rx.next().await.unwrap();

    // Assert
    let processed = {
        let g = collected_items.lock().await;
        g.clone()
    };
    assert_eq!(processed.len(), 10,);
    assert_eq!(processed[0], TestData::person_alice());
    assert_eq!(processed[1], TestData::person_bob());
    assert_eq!(processed[2], TestData::person_charlie());
    assert_eq!(processed[3], TestData::person_diane());
    assert_eq!(processed[4], TestData::person_dave());
    assert_eq!(processed[5], TestData::animal_dog());
    assert_eq!(processed[6], TestData::animal_cat());
    assert_eq!(processed[7], TestData::animal_ant());
    assert_eq!(processed[8], TestData::animal_spider());
    assert_eq!(processed[9], TestData::plant_rose());
    drop(processed);

    Ok(())
}

#[tokio::test]
async fn test_subscribe_latest_no_skipping_no_error_no_cancellation_no_concurrent_processing(
) -> Result<()> {
    // Arrange
    let active_count = Arc::new(AtomicUsize::new(0));
    let max_concurrent = Arc::new(AtomicUsize::new(0));
    let processed_count = Arc::new(AtomicUsize::new(0));
    let (notify_tx, mut notify_rx) = unbounded();

    let (started_tx, mut started_rx) = unbounded::<()>();
    let (finish_tx, finish_rx) = unbounded::<()>();
    let finish_rx_shared = Arc::new(FutureMutex::new(finish_rx));

    let (tx, rx) = unbounded::<Sequenced<TestData>>();
    let stream = rx;
    let stream = stream.map(|timestamped| timestamped.into_inner());

    let func = {
        let active_count = active_count.clone();
        let max_concurrent = max_concurrent.clone();
        let processed_count = processed_count.clone();
        let notify_tx = notify_tx.clone();
        let started_tx = started_tx.clone();
        let finish_rx_shared = finish_rx_shared.clone();
        move |_item, _| {
            let active_count = active_count.clone();
            let max_concurrent = max_concurrent.clone();
            let processed_count = processed_count.clone();
            let notify_tx = notify_tx.clone();
            let started_tx = started_tx.clone();
            let finish_rx_shared = finish_rx_shared.clone();
            async move {
                let current = active_count.fetch_add(1, Ordering::SeqCst) + 1;
                max_concurrent.fetch_max(current, Ordering::SeqCst);

                let _ = started_tx.unbounded_send(());

                let _ = finish_rx_shared.lock().await.next().await;

                active_count.fetch_sub(1, Ordering::SeqCst);
                processed_count.fetch_add(1, Ordering::SeqCst);
                let _ = notify_tx.unbounded_send(());

                Ok::<(), TestError>(())
            }
        }
    };

    let error_callback = |_err: TestError| {
        eprintln!("Unexpected error");
    };

    spawn({
        async move {
            stream
                .subscribe_latest(func, error_callback, None)
                .await
                .expect("subscribe_latest should succeed");
        }
    });

    // Act
    let n = 10;
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    for i in 0..n {
        started_rx.next().await.expect("processing started");

        if i + 1 < n {
            tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
        }

        let _ = finish_tx.unbounded_send(());
        notify_rx.next().await.expect("processing completed");
    }

    // Assert
    let max = max_concurrent.load(Ordering::SeqCst);
    assert_eq!(max, 1);

    let final_active = active_count.load(Ordering::SeqCst);
    assert_eq!(final_active, 0);

    let done = processed_count.load(Ordering::SeqCst);
    assert_eq!(done, n);

    Ok(())
}

#[tokio::test]
async fn test_subscribe_latest_no_skipping_no_error_no_cancellation_token_empty_stream(
) -> Result<()> {
    // Arrange
    let collected_items = Arc::new(FutureMutex::new(Vec::<TestData>::new()));
    let collected_items_clone = collected_items.clone();

    let (tx, rx) = unbounded::<Sequenced<TestData>>();
    let stream = rx;
    let stream = stream.map(|timestamped| timestamped.into_inner());

    let func = move |item, _| {
        let collected_items = collected_items_clone.clone();
        async move {
            collected_items.lock().await.push(item);
            Ok::<(), TestError>(())
        }
    };

    let error_callback = |_err: TestError| {
        eprintln!("Unexpected error");
    };

    let task_handle = spawn({
        async move {
            stream
                .subscribe_latest(func, error_callback, None)
                .await
                .expect("subscribe_latest should succeed");
        }
    });

    // Act
    drop(tx);
    task_handle.await.unwrap();

    // Assert
    assert_eq!(*collected_items.lock().await, Vec::<TestData>::new());

    Ok(())
}

#[tokio::test]
async fn test_subscribe_latest_no_skipping_no_errors_with_cancellation() -> Result<()> {
    // Arrange
    let collected_items = Arc::new(FutureMutex::new(Vec::new()));
    let collected_items_clone = collected_items.clone();
    let (notify_tx, mut notify_rx) = unbounded();
    let (tx, rx) = unbounded::<Sequenced<TestData>>();
    let stream = rx;
    let stream = stream.map(|timestamped| timestamped.into_inner());

    let func = {
        let collected_items = collected_items_clone.clone();
        let notify_tx = notify_tx.clone();
        move |item, ctx: CancellationToken| {
            let collected_items = collected_items.clone();
            let notify_tx = notify_tx.clone();
            async move {
                if ctx.is_cancelled() {
                    let _ = notify_tx.unbounded_send(());
                    return Ok(());
                }

                collected_items.lock().await.push(item);
                let _ = notify_tx.unbounded_send(());

                Ok::<(), TestError>(())
            }
        }
    };

    let error_callback = |_err: TestError| {
        eprintln!("Error occurred.");
    };

    let cancellation_token = CancellationToken::new();
    spawn({
        let cancellation_token = cancellation_token.clone();

        async move {
            stream
                .subscribe_latest(func, error_callback, Some(cancellation_token))
                .await
                .expect("subscribe_latest should succeed");
        }
    });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    notify_rx.next().await.expect("Alice processed");

    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    notify_rx.next().await.expect("Bob processed");

    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;
    notify_rx.next().await.expect("Charlie processed");

    cancellation_token.cancel();

    tx.unbounded_send(Sequenced::new(TestData::person_dave()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    let processed = {
        let g = collected_items.lock().await;
        g.clone()
    };
    assert_eq!(processed.len(), 3,);
    assert_eq!(processed[0], TestData::person_alice());
    assert_eq!(processed[1], TestData::person_bob());
    assert_eq!(processed[2], TestData::person_charlie());
    assert!(!processed.contains(&TestData::person_dave()));
    assert!(!processed.contains(&TestData::animal_dog()));

    Ok(())
}

#[tokio::test]
async fn test_subscribe_latest_no_skipping_with_cancellation_and_errors() -> Result<()> {
    // Arrange
    let collected_items = Arc::new(FutureMutex::new(Vec::new()));
    let collected_items_clone = collected_items.clone();
    let (notify_tx, mut notify_rx) = unbounded();

    let (tx, rx) = unbounded::<Sequenced<TestData>>();
    let stream = rx;
    let stream = stream.map(|timestamped| timestamped.into_inner());

    let func = {
        let collected_items = collected_items_clone.clone();
        let notify_tx = notify_tx.clone();
        move |item: TestData, _| {
            let collected_items = collected_items.clone();
            let notify_tx = notify_tx.clone();
            async move {
                if matches!(&item, TestData::Animal(_)) {
                    let _ = notify_tx.unbounded_send(());
                    return Err(TestError::new("Animal processing error"));
                }

                collected_items.lock().await.push(item);
                let _ = notify_tx.unbounded_send(());

                Ok::<(), TestError>(())
            }
        }
    };

    let error_callback = |err: TestError| {
        eprintln!("Error occurred: {err:?}");
    };

    let cancellation_token = CancellationToken::new();
    spawn({
        let cancellation_token = cancellation_token.clone();

        async move {
            stream
                .subscribe_latest(func, error_callback, Some(cancellation_token))
                .await
                .expect("subscribe_latest should succeed");
        }
    });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    notify_rx.next().await.unwrap();

    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    notify_rx.next().await.unwrap();

    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    notify_rx.next().await.unwrap();

    cancellation_token.cancel();

    tx.unbounded_send(Sequenced::new(TestData::person_diane()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;

    // Assert
    let processed = {
        let g = collected_items.lock().await;
        g.clone()
    };
    assert_eq!(processed.len(), 2);
    assert!(processed.contains(&TestData::person_alice()),);
    assert!(processed.contains(&TestData::person_bob()));
    assert!(!processed.contains(&TestData::person_diane()));
    assert!(!processed.contains(&TestData::animal_cat()));
    assert!(!processed.contains(&TestData::animal_dog()));

    Ok(())
}

#[tokio::test]
async fn test_subscribe_latest_no_skipping_with_error_no_cancellation() -> Result<()> {
    // Arrange
    let collected_items = Arc::new(FutureMutex::new(Vec::new()));
    let collected_items_clone = collected_items.clone();
    let (notify_tx, mut notify_rx) = unbounded();

    let (tx, rx) = unbounded::<Sequenced<TestData>>();
    let stream = rx;
    let stream = stream.map(|timestamped| timestamped.into_inner());

    let func = {
        let collected_items = collected_items_clone.clone();
        let notify_tx = notify_tx.clone();
        move |item: TestData, _| {
            let collected_items = collected_items.clone();
            let notify_tx = notify_tx.clone();
            async move {
                if matches!(&item, TestData::Person(p) if p.name == "Bob" || p.name == "Dave") {
                    let _ = notify_tx.unbounded_send(());
                    return Err(TestError::new(format!("Failed to process {item:?}")));
                }

                collected_items.lock().await.push(item);
                let _ = notify_tx.unbounded_send(());

                Ok::<(), TestError>(())
            }
        }
    };

    let error_callback = |err: TestError| {
        eprintln!("Error occurred: {err:?}");
    };

    spawn({
        async move {
            stream
                .subscribe_latest(func, error_callback, None)
                .await
                .expect("subscribe_latest should succeed");
        }
    });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    notify_rx.next().await.unwrap();

    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    notify_rx.next().await.unwrap();

    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;
    notify_rx.next().await.unwrap();

    tx.unbounded_send(Sequenced::new(TestData::person_dave()))?;
    notify_rx.next().await.unwrap();

    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    notify_rx.next().await.unwrap();

    // Assert
    let processed = {
        let g = collected_items.lock().await;
        g.clone()
    };
    assert_eq!(processed.len(), 3);
    assert!(processed.contains(&TestData::person_alice()),);
    assert!(processed.contains(&TestData::person_charlie()),);
    assert!(processed.contains(&TestData::animal_dog()),);
    assert!(!processed.contains(&TestData::person_bob()),);
    assert!(!processed.contains(&TestData::person_dave()),);

    Ok(())
}

#[tokio::test]
async fn test_subscribe_latest_single_item() -> Result<()> {
    // Arrange
    let collected_items = Arc::new(FutureMutex::new(Vec::new()));
    let collected_items_clone = collected_items.clone();
    let (notify_tx, mut notify_rx) = unbounded();

    let (tx, rx) = unbounded::<Sequenced<TestData>>();
    let stream = rx;
    let stream = stream.map(|timestamped| timestamped.into_inner());

    let func = {
        let collected_items = collected_items_clone.clone();
        let notify_tx = notify_tx.clone();
        move |item, _| {
            let collected_items = collected_items.clone();
            let notify_tx = notify_tx.clone();
            async move {
                yield_now().await;
                collected_items.lock().await.push(item);
                let _ = notify_tx.unbounded_send(());
                Ok::<(), TestError>(())
            }
        }
    };

    let error_callback = |_err: TestError| {
        eprintln!("Unexpected error");
    };

    let task_handle = spawn({
        async move {
            stream
                .subscribe_latest(func, error_callback, None)
                .await
                .expect("subscribe_latest should succeed");
        }
    });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    notify_rx.next().await.unwrap();

    // Assert
    let processed = {
        let g = collected_items.lock().await;
        g.clone()
    };
    assert_eq!(processed.len(), 1);
    assert_eq!(processed[0], TestData::person_alice());

    drop(tx);
    task_handle.await.unwrap();

    Ok(())
}

#[tokio::test]
async fn test_subscribe_latest_with_skipping_no_error_no_cancellation() -> Result<()> {
    // Arrange
    let collected_items = Arc::new(FutureMutex::new(Vec::new()));
    let collected_items_clone = collected_items.clone();
    let (notify_tx, mut notify_rx) = unbounded();

    let (gate_tx, gate_rx) = unbounded::<()>();
    let gate_rx_shared = Arc::new(FutureMutex::new(Some(gate_rx)));

    let (start_tx, mut start_rx) = unbounded::<()>();
    let start_tx_shared = Arc::new(FutureMutex::new(Some(start_tx)));

    let (tx, rx) = unbounded::<Sequenced<TestData>>();
    let stream = rx;
    let (pulled_tx, mut pulled_rx) = unbounded::<()>();
    let stream = stream.map(move |timestamped| {
        let _ = pulled_tx.unbounded_send(());
        timestamped.into_inner()
    });

    let func = {
        let collected_items = collected_items_clone.clone();
        let notify_tx = notify_tx.clone();
        let gate_rx_shared = gate_rx_shared.clone();
        let start_tx_shared = start_tx_shared.clone();
        move |item, _| {
            let collected_items = collected_items.clone();
            let notify_tx = notify_tx.clone();
            let gate_rx_shared = gate_rx_shared.clone();
            let start_tx_shared = start_tx_shared.clone();
            async move {
                let value = start_tx_shared.lock().await.take();
                if let Some(tx) = value {
                    let _ = tx.unbounded_send(());
                }

                let value = gate_rx_shared.lock().await.take();
                if let Some(mut rx) = value {
                    let _ = rx.next().await;
                }

                collected_items.lock().await.push(item);
                let _ = notify_tx.unbounded_send(());
                Ok::<(), TestError>(())
            }
        }
    };

    let error_callback = |err: TestError| {
        eprintln!("Error occurred: {err:?}");
    };

    spawn({
        async move {
            stream
                .subscribe_latest(func, error_callback, None)
                .await
                .expect("subscribe_latest should succeed");
        }
    });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    start_rx.next().await.expect("first processing started");

    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_diane()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_dave()))?;
    for _ in 1..=5 {
        pulled_rx.next().await.expect("item pulled");
    }

    let _ = gate_tx.unbounded_send(());

    notify_rx
        .next()
        .await
        .expect("Alice should be processed first");
    notify_rx
        .next()
        .await
        .expect("Latest (Dave) should be processed next");

    // Assert
    let processed = {
        let g = collected_items.lock().await;
        g.clone()
    };
    assert_eq!(processed.len(), 2,);
    assert_eq!(processed[0], TestData::person_alice(),);
    assert_eq!(processed[1], TestData::person_dave(),);
    assert!(!processed.contains(&TestData::person_bob()));
    assert!(!processed.contains(&TestData::person_charlie()));
    assert!(!processed.contains(&TestData::person_diane()));

    Ok(())
}

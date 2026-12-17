// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::stream_item::StreamItem;
use fluxion_core::timestamped::Timestamped;
use fluxion_rx::runtime::impls::tokio::tokio_timer::TokioTimer;
use fluxion_rx::runtime::timer::Timer;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::stream::take_while_with::take_while_ext::TakeWhileExt;
use fluxion_rx::time::throttle::throttle_ext::ThrottleExt;
use fluxion_rx::time::tokio_timestamped::TokioTimestamped;
use fluxion_test_utils::helpers::{test_channel, test_channel_with_errors};
use fluxion_test_utils::person::Person;
use fluxion_test_utils::test_data::TestData;
use fluxion_test_utils::test_receiver_ext::TestReceiverExt;
use fluxion_test_utils::test_stream_ext::TestStreamExt;
use futures::StreamExt;
use futures::channel::mpsc::unbounded;
use std::time::Duration;
use tokio::spawn;
use tokio::time::{advance, pause};

#[tokio::test]
async fn test_throttle_before_map_ordered() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let throttled = stream
        .throttle(Duration::from_millis(100))
        .map_ordered(|x| {
            let val = if let TestData::Person(p) = x.value() {
                TestData::Person(Person {
                    name: p.name.clone(),
                    age: p.age * 2,
                })
            } else {
                x.value().clone()
            };
            TokioTimestamped::new(val, x.timestamp())
        });

    let (result_tx, mut result_rx) = unbounded();

    spawn(async move {
        let mut stream = throttled;
        while let Some(item) = stream.next().await {
            if let StreamItem::Value(val) = item {
                let _ = result_tx.unbounded_send(val.into_inner());
            }
        }
    });

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;
    advance(Duration::from_millis(1)).await;

    // Assert
    let received = result_rx.recv_timeout(100).await.unwrap();
    assert_eq!(
        received,
        TestData::Person(Person {
            name: String::from("Alice"),
            age: 50
        })
    );

    tx.unbounded_send(TokioTimestamped::new(TestData::person_bob(), timer.now()))?;
    advance(Duration::from_millis(1)).await;
    result_rx.assert_no_recv(100).await;

    Ok(())
}

#[tokio::test]
async fn test_throttle_chained_with_map() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let throttled = stream
        .map_ordered(|x| {
            let val = if let TestData::Person(p) = x.value() {
                TestData::Person(Person {
                    name: p.name.clone(),
                    age: p.age * 2,
                })
            } else {
                x.value().clone()
            };
            TokioTimestamped::new(val, x.timestamp())
        })
        .throttle(Duration::from_millis(100));

    let (result_tx, mut result_rx) = unbounded();

    spawn(async move {
        let mut stream = throttled;
        while let Some(item) = stream.next().await {
            let _ = result_tx.unbounded_send(item.unwrap().into_inner());
        }
    });

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;

    // Assert
    assert_eq!(
        result_rx.recv_timeout(1000).await.unwrap(),
        TestData::Person(Person {
            name: "Alice".to_string(),
            age: 50
        })
    );

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_bob(), timer.now()))?;

    // Assert
    result_rx.assert_no_recv(100).await;

    // Act
    tx.unbounded_send(TokioTimestamped::new(
        TestData::person_charlie(),
        timer.now(),
    ))?;

    // Assert
    assert_eq!(
        result_rx.recv_timeout(1000).await.unwrap(),
        TestData::Person(Person {
            name: "Charlie".to_string(),
            age: 70
        })
    );

    Ok(())
}

#[tokio::test]
async fn test_throttle_chained_with_map_error_propagation() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel_with_errors::<TokioTimestamped<TestData>>();

    let throttled = stream
        .map_ordered(|x| {
            let val = if let TestData::Person(p) = x.value() {
                TestData::Person(Person {
                    name: p.name.clone(),
                    age: p.age * 2,
                })
            } else {
                x.value().clone()
            };
            TokioTimestamped::new(val, x.timestamp())
        })
        .throttle(Duration::from_millis(100));

    let (result_tx, mut result_rx) = unbounded();

    spawn(async move {
        let mut stream = throttled;
        while let Some(item) = stream.next().await {
            result_tx.unbounded_send(item).unwrap();
        }
    });

    // Act
    let error = FluxionError::stream_error("test error");
    tx.unbounded_send(StreamItem::Error(error.clone()))?;

    // Assert
    assert_eq!(
        result_rx
            .recv_timeout(1000)
            .await
            .unwrap()
            .err()
            .expect("Expected Error")
            .to_string(),
        error.to_string()
    );

    // Act
    tx.unbounded_send(StreamItem::Value(TokioTimestamped::new(
        TestData::person_alice(),
        timer.now(),
    )))?;

    // Assert
    assert_eq!(
        *result_rx
            .recv_timeout(1000)
            .await
            .unwrap()
            .ok()
            .expect("Expected Value")
            .value(),
        TestData::Person(Person {
            name: "Alice".to_string(),
            age: 50
        })
    );

    Ok(())
}

#[tokio::test]
async fn test_throttle_chained_with_take_while_with() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let (filter_tx, filter_stream) = test_channel::<TokioTimestamped<bool>>();

    let throttled = stream
        .take_while_with(filter_stream, |&condition| condition)
        .throttle(Duration::from_millis(100));

    let (result_tx, mut result_rx) = unbounded();

    spawn(async move {
        let mut stream = throttled.map(|item| item.map(|x| x.into_inner()));
        while let Some(item) = stream.next().await {
            let _ = result_tx.unbounded_send(item.unwrap());
        }
    });

    // Act
    filter_tx.unbounded_send(TokioTimestamped::new(true, timer.now()))?;
    advance(Duration::from_millis(1)).await;
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;

    // Assert
    assert_eq!(
        result_rx.recv_timeout(1000).await.unwrap(),
        TestData::person_alice()
    );

    tx.unbounded_send(TokioTimestamped::new(TestData::person_bob(), timer.now()))?;
    result_rx.assert_no_recv(50).await;

    advance(Duration::from_millis(100)).await;
    tx.unbounded_send(TokioTimestamped::new(
        TestData::person_charlie(),
        timer.now(),
    ))?;
    assert_eq!(
        result_rx.recv_timeout(1000).await.unwrap(),
        TestData::person_charlie()
    );

    filter_tx.unbounded_send(TokioTimestamped::new(false, timer.now()))?;
    advance(Duration::from_millis(100)).await;

    tx.unbounded_send(TokioTimestamped::new(TestData::person_diane(), timer.now()))?;
    result_rx.assert_no_recv(100).await;

    Ok(())
}

#[tokio::test]
async fn test_throttle_chained_with_throttle() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let throttled = stream
        .throttle(Duration::from_millis(100))
        .throttle(Duration::from_millis(200));

    let (result_tx, mut result_rx) = unbounded();

    spawn(async move {
        let mut stream = throttled.map(|x| x.map(|v| v.into_inner()));
        while let Some(item) = stream.next().await {
            let _ = result_tx.unbounded_send(item.unwrap());
        }
    });

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;

    // Assert
    assert_eq!(
        result_rx.recv_timeout(1000).await.unwrap(),
        TestData::person_alice()
    );

    advance(Duration::from_millis(49)).await;
    tx.unbounded_send(TokioTimestamped::new(TestData::person_bob(), timer.now()))?;
    result_rx.assert_no_recv(50).await;

    advance(Duration::from_millis(10)).await;
    tx.unbounded_send(TokioTimestamped::new(
        TestData::person_charlie(),
        timer.now(),
    ))?;
    result_rx.assert_no_recv(50).await;

    advance(Duration::from_millis(50)).await;
    tx.unbounded_send(TokioTimestamped::new(TestData::person_diane(), timer.now()))?;
    assert_eq!(
        result_rx.recv_timeout(1000).await.unwrap(),
        TestData::person_diane()
    );

    Ok(())
}

#[tokio::test]
async fn test_throttle_drops_intermediate_values() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut throttled = stream.throttle(Duration::from_millis(100));

    // Act
    tx.unbounded_send(TokioTimestamped::new(
        TestData::Person(Person {
            name: "Alice".to_string(),
            age: 0,
        }),
        timer.now(),
    ))?;

    // Assert
    assert_eq!(
        *throttled.unwrap_next(100).await.unwrap().value(),
        TestData::Person(Person {
            name: "Alice".to_string(),
            age: 0
        })
    );

    // Act
    for i in 1..10 {
        tx.unbounded_send(TokioTimestamped::new(
            TestData::Person(Person {
                name: "Alice".to_string(),
                age: i,
            }),
            timer.now(),
        ))?;

        // Assert
        throttled.assert_no_element_emitted(0).await;
    }

    // Act
    advance(Duration::from_millis(99)).await;

    // Assert
    throttled.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(1)).await;
    tx.unbounded_send(TokioTimestamped::new(
        TestData::Person(Person {
            name: "Alice".to_string(),
            age: 10,
        }),
        timer.now(),
    ))?;

    // Assert
    assert_eq!(
        *throttled.unwrap_next(100).await.unwrap().value(),
        TestData::Person(Person {
            name: "Alice".to_string(),
            age: 10
        })
    );

    Ok(())
}

#[tokio::test]
async fn test_throttle_pending_during_throttle_period() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut throttled = stream.throttle(Duration::from_millis(500));

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;

    // Assert
    assert_eq!(
        *throttled.unwrap_next(100).await.unwrap().value(),
        TestData::person_alice()
    );

    // Act
    advance(Duration::from_millis(250)).await;
    tx.unbounded_send(TokioTimestamped::new(TestData::person_bob(), timer.now()))?;
    tx.unbounded_send(TokioTimestamped::new(
        TestData::person_charlie(),
        timer.now(),
    ))?;

    // Assert
    throttled.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(250)).await;

    // Assert
    throttled.assert_no_element_emitted(0).await;

    Ok(())
}

#[tokio::test]
async fn test_throttle_pending_then_timer_expires() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut throttled = stream.throttle(Duration::from_millis(500));

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;

    // Assert
    assert_eq!(
        *throttled.unwrap_next(100).await.unwrap().value(),
        TestData::person_alice()
    );

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_bob(), timer.now()))?;
    advance(Duration::from_millis(499)).await;

    // Assert
    throttled.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(1)).await;
    tx.unbounded_send(TokioTimestamped::new(
        TestData::person_charlie(),
        timer.now(),
    ))?;

    // Assert
    assert_eq!(
        *throttled.unwrap_next(100).await.unwrap().value(),
        TestData::person_charlie()
    );

    Ok(())
}

#[tokio::test]
async fn test_throttle_pending_without_values() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();

    // Act
    let mut throttled = stream.throttle(Duration::from_millis(500));

    // Assert
    throttled.assert_no_element_emitted(0).await;

    throttled.assert_no_element_emitted(0).await;

    // Act
    let timer = TokioTimer;
    pause();
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;

    // Assert
    assert_eq!(
        *throttled.unwrap_next(100).await.unwrap().value(),
        TestData::person_alice()
    );

    Ok(())
}

#[tokio::test]
async fn test_throttle_propagates_errors_during_throttle() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel_with_errors::<TokioTimestamped<TestData>>();
    let throttled = stream.throttle(Duration::from_secs(1));
    let (result_tx, mut result_rx) = unbounded();

    spawn(async move {
        let mut stream = throttled;
        while let Some(item) = stream.next().await {
            let _ = result_tx.unbounded_send(item);
        }
    });

    // Act
    tx.unbounded_send(StreamItem::Value(TokioTimestamped::new(
        TestData::person_alice(),
        timer.now(),
    )))?;
    let _ = result_rx.recv_timeout(1000).await;

    let error = FluxionError::stream_error("error during throttle");
    tx.unbounded_send(StreamItem::Error(error.clone()))?;

    // Assert
    assert_eq!(
        result_rx
            .recv_timeout(1000)
            .await
            .unwrap()
            .err()
            .expect("Expected Error")
            .to_string(),
        error.to_string()
    );

    // Act
    tx.unbounded_send(StreamItem::Value(TokioTimestamped::new(
        TestData::person_bob(),
        timer.now(),
    )))?;
    advance(Duration::from_millis(100)).await;

    // Assert
    result_rx.assert_no_recv(100).await;

    Ok(())
}

#[tokio::test]
async fn test_throttle_propagates_errors_immediately() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel_with_errors::<TokioTimestamped<TestData>>();
    let throttled = stream.throttle(Duration::from_secs(1));
    let (result_tx, mut result_rx) = unbounded();

    spawn(async move {
        let mut stream = throttled;
        while let Some(item) = stream.next().await {
            let _ = result_tx.unbounded_send(item);
        }
    });

    // Act
    let error = FluxionError::stream_error("test error");
    tx.unbounded_send(StreamItem::Error(error.clone()))?;

    // Assert
    assert_eq!(
        result_rx
            .recv_timeout(1000)
            .await
            .unwrap()
            .err()
            .expect("Expected Error")
            .to_string(),
        error.to_string()
    );

    // Act
    tx.unbounded_send(StreamItem::Value(TokioTimestamped::new(
        TestData::person_alice(),
        timer.now(),
    )))?;

    // Assert
    assert_eq!(
        *result_rx
            .recv_timeout(1000)
            .await
            .unwrap()
            .ok()
            .expect("Expected Value")
            .value(),
        TestData::person_alice()
    );

    Ok(())
}

#[tokio::test]
async fn test_throttle_returns_pending_while_throttling() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut throttled = stream.throttle(Duration::from_millis(500));

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;

    // Assert
    assert_eq!(
        *throttled.unwrap_next(100).await.unwrap().value(),
        TestData::person_alice()
    );

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_bob(), timer.now()))?;

    // Assert
    throttled.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(500)).await;
    tx.unbounded_send(TokioTimestamped::new(
        TestData::person_charlie(),
        timer.now(),
    ))?;

    // Assert
    assert_eq!(
        *throttled.unwrap_next(100).await.unwrap().value(),
        TestData::person_charlie()
    );

    Ok(())
}

#[tokio::test]
async fn test_throttle_with_instant_timestamped() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let throttled = stream.throttle(Duration::from_secs(1));
    let (result_tx, mut result_rx) = unbounded();

    spawn(async move {
        let mut stream = throttled;
        while let Some(item) = stream.next().await {
            result_tx
                .unbounded_send(item.unwrap().into_inner())
                .unwrap();
        }
    });

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;

    // Assert
    assert_eq!(
        result_rx.recv_timeout(1000).await.unwrap(),
        TestData::person_alice()
    );

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_bob(), timer.now()))?;
    advance(Duration::from_millis(100)).await;

    // Assert
    result_rx.assert_no_recv(100).await;

    // Act
    advance(Duration::from_millis(900)).await;
    tx.unbounded_send(TokioTimestamped::new(
        TestData::person_charlie(),
        timer.now(),
    ))?;

    // Assert
    assert_eq!(
        result_rx.recv_timeout(1000).await.unwrap(),
        TestData::person_charlie()
    );

    Ok(())
}

#[tokio::test]
async fn test_throttle_zero_duration() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut throttled = stream.throttle(Duration::from_millis(0));

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;
    advance(Duration::from_millis(100)).await;

    // Assert
    assert_eq!(
        *throttled.unwrap_next(100).await.unwrap().value(),
        TestData::person_alice()
    );

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_bob(), timer.now()))?;
    advance(Duration::from_millis(100)).await;

    // Assert
    assert_eq!(
        *throttled.unwrap_next(100).await.unwrap().value(),
        TestData::person_bob()
    );

    // Act
    tx.unbounded_send(TokioTimestamped::new(
        TestData::person_charlie(),
        timer.now(),
    ))?;
    advance(Duration::from_millis(100)).await;

    // Assert
    assert_eq!(
        *throttled.unwrap_next(100).await.unwrap().value(),
        TestData::person_charlie()
    );

    Ok(())
}

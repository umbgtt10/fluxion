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
use fluxion_rx::stream::combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::stream::scan_ordered::scan_ordered_ext::ScanOrderedExt;
use fluxion_rx::stream::with_previous::WithPrevious;
use fluxion_rx::time::timeout::timeout_ext::TimeoutExt;
use fluxion_rx::time::tokio_timestamped::TokioTimestamped;
use fluxion_test_utils::helpers::{
    assert_no_element_emitted, assert_no_recv, recv_timeout, test_channel,
    test_channel_with_errors, unwrap_stream,
};
use fluxion_test_utils::test_data::{person_alice, person_bob, TestData};
use futures::channel::mpsc::unbounded;
use futures::StreamExt;
use std::time::Duration;
use tokio::spawn;
use tokio::time::{advance, pause};

#[tokio::test]
async fn test_timeout_before_map_ordered() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let pipeline = stream
        .timeout(Duration::from_millis(100))
        .map_ordered(|item| TokioTimestamped::new(item.value().clone(), item.timestamp()));
    let (result_tx, mut result_rx) = unbounded();

    spawn(async move {
        let mut stream = pipeline;
        while let Some(item) = stream.next().await {
            if let StreamItem::Value(val) = item {
                result_tx.unbounded_send(val.into_inner()).unwrap();
            }
        }
    });

    // Act
    tx.unbounded_send(TokioTimestamped::new(person_alice(), timer.now()))?;
    advance(Duration::from_millis(50)).await;

    // Assert
    assert_eq!(
        recv_timeout(&mut result_rx, 1000).await.unwrap(),
        person_alice()
    );

    // Act
    tx.unbounded_send(TokioTimestamped::new(person_bob(), timer.now()))?;
    advance(Duration::from_millis(50)).await;

    // Assert
    assert_eq!(
        recv_timeout(&mut result_rx, 1000).await.unwrap(),
        person_bob()
    );

    Ok(())
}

#[tokio::test]
async fn test_timeout_chained_error_propagation() -> Result<()> {
    // Arrange
    pause();

    let (tx, stream) = test_channel_with_errors::<TokioTimestamped<TestData>>();
    let pipeline = stream
        .map_ordered(|item| TokioTimestamped::new(item.value().clone(), item.timestamp()))
        .timeout(Duration::from_millis(100));
    let (result_tx, mut result_rx) = unbounded();

    spawn(async move {
        let mut stream = pipeline;
        while let Some(item) = stream.next().await {
            result_tx.unbounded_send(item).unwrap();
        }
    });

    // Act
    let error = FluxionError::stream_error("Chain Error");
    tx.unbounded_send(StreamItem::Error(error))?;

    // Assert
    assert_eq!(
        recv_timeout(&mut result_rx, 100)
            .await
            .unwrap()
            .err()
            .unwrap()
            .to_string(),
        "Stream processing error: Chain Error"
    );

    // Act
    advance(Duration::from_millis(50)).await;

    // Assert
    assert_no_recv(&mut result_rx, 50).await;

    // Act
    advance(Duration::from_millis(100)).await;

    // Assert
    assert_eq!(
        recv_timeout(&mut result_rx, 100)
            .await
            .unwrap()
            .err()
            .unwrap()
            .to_string(),
        "Timeout error: Timeout"
    );

    Ok(())
}

#[tokio::test]
async fn test_timeout_chained_with_combine_with_previous() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let pipeline = stream
        .combine_with_previous()
        .map_ordered(|wp| {
            let timestamp = wp.current().timestamp();
            let current_val = wp.current().value().clone();
            let previous_val = wp.previous().map(|p| p.value().clone());
            TokioTimestamped::new(WithPrevious::new(previous_val, current_val), timestamp)
        })
        .timeout(Duration::from_millis(100));

    let (result_tx, mut result_rx) = unbounded();

    spawn(async move {
        let mut stream = pipeline;
        while let Some(item) = stream.next().await {
            if let StreamItem::Value(val) = item {
                let wp = val.into_inner();
                let _ = result_tx.unbounded_send((wp.previous().cloned(), wp.current().clone()));
            }
        }
    });

    // Act
    tx.unbounded_send(TokioTimestamped::new(person_alice(), timer.now()))?;
    advance(Duration::from_millis(50)).await;

    // Assert
    assert_eq!(
        recv_timeout(&mut result_rx, 1000).await.unwrap(),
        (None, person_alice())
    );

    // Act
    tx.unbounded_send(TokioTimestamped::new(person_bob(), timer.now()))?;
    advance(Duration::from_millis(50)).await;

    // Assert
    assert_eq!(
        recv_timeout(&mut result_rx, 1000).await.unwrap(),
        (Some(person_alice()), person_bob())
    );

    // Act
    advance(Duration::from_millis(100)).await;

    // Assert
    assert_no_recv(&mut result_rx, 100).await;

    Ok(())
}

#[tokio::test]
async fn test_timeout_chained_with_map() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let pipeline = stream
        .map_ordered(|item| TokioTimestamped::new(item.value().clone(), item.timestamp()))
        .timeout(Duration::from_millis(100));
    let (result_tx, mut result_rx) = unbounded();

    spawn(async move {
        let mut stream = pipeline;
        while let Some(item) = stream.next().await {
            if let StreamItem::Value(val) = item {
                result_tx.unbounded_send(val.into_inner()).unwrap();
            }
        }
    });

    // Act
    tx.unbounded_send(TokioTimestamped::new(person_alice(), timer.now()))?;
    advance(Duration::from_millis(50)).await;

    // Assert
    assert_eq!(
        recv_timeout(&mut result_rx, 1000).await.unwrap(),
        person_alice()
    );

    // Act
    advance(Duration::from_millis(100)).await;

    // Assert
    assert_no_recv(&mut result_rx, 100).await;

    Ok(())
}

#[tokio::test]
async fn test_timeout_chained_with_scan_ordered() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let pipeline = stream
        .scan_ordered(0u32, |acc, item| {
            let val = match item {
                TestData::Person(p) => p.age,
                _ => 0,
            };
            *acc += val;
            *acc
        })
        .timeout(Duration::from_millis(100));

    let (result_tx, mut result_rx) = unbounded::<TokioTimestamped<u32>>();

    spawn(async move {
        let mut stream = pipeline;
        while let Some(item) = stream.next().await {
            if let StreamItem::Value(val) = item {
                let _ = result_tx.unbounded_send(val);
            }
        }
    });

    // Act
    tx.unbounded_send(TokioTimestamped::new(person_alice(), timer.now()))?;
    advance(Duration::from_millis(50)).await;

    // Assert
    assert_eq!(
        *recv_timeout(&mut result_rx, 1000).await.unwrap().value(),
        25
    );

    // Act
    tx.unbounded_send(TokioTimestamped::new(person_bob(), timer.now()))?;
    advance(Duration::from_millis(50)).await;

    // Assert
    assert_eq!(
        *recv_timeout(&mut result_rx, 1000).await.unwrap().value(),
        55
    );

    // Act
    advance(Duration::from_millis(100)).await;

    // Assert
    assert_no_recv(&mut result_rx, 100).await;

    Ok(())
}

#[tokio::test]
async fn test_timeout_error_propagation() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel_with_errors::<TokioTimestamped<TestData>>();
    let timed_out = stream.timeout(Duration::from_millis(100));
    let (result_tx, mut result_rx) = unbounded();

    spawn(async move {
        let mut stream = timed_out;
        while let Some(item) = stream.next().await {
            result_tx.unbounded_send(item).unwrap();
        }
    });

    // Act
    let error = FluxionError::stream_error("Test Error");
    tx.unbounded_send(StreamItem::Error(error))?;

    // Assert
    assert_eq!(
        recv_timeout(&mut result_rx, 100)
            .await
            .unwrap()
            .err()
            .unwrap()
            .to_string(),
        "Stream processing error: Test Error"
    );

    // Act
    advance(Duration::from_millis(50)).await;
    tx.unbounded_send(StreamItem::Value(TokioTimestamped::new(
        person_alice(),
        timer.now(),
    )))?;

    // Assert
    assert_eq!(
        *recv_timeout(&mut result_rx, 100)
            .await
            .unwrap()
            .unwrap()
            .value(),
        person_alice()
    );

    Ok(())
}

#[tokio::test]
async fn test_timeout_no_emission() -> Result<()> {
    // Arrange
    pause();

    let (_tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let timed_out = stream.timeout(Duration::from_millis(100));
    let (result_tx, mut result_rx) = unbounded();

    spawn(async move {
        let mut stream = timed_out;
        while let Some(item) = stream.next().await {
            result_tx.unbounded_send(item).unwrap();
        }
    });

    // Act
    advance(Duration::from_millis(150)).await;

    // Assert
    assert_eq!(
        recv_timeout(&mut result_rx, 100)
            .await
            .unwrap()
            .err()
            .unwrap()
            .to_string(),
        "Timeout error: Timeout"
    );

    assert_no_recv(&mut result_rx, 100).await;

    Ok(())
}

#[tokio::test]
async fn test_timeout_pending_then_timer_expires() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut timeout_stream = stream.timeout(Duration::from_millis(500));

    // Act
    tx.unbounded_send(TokioTimestamped::new(person_alice(), timer.now()))?;

    // Assert
    assert_eq!(
        *unwrap_stream(&mut timeout_stream, 100)
            .await
            .unwrap()
            .value(),
        person_alice()
    );

    // Act
    advance(Duration::from_millis(300)).await;

    // Assert
    assert_no_element_emitted(&mut timeout_stream, 0).await;

    // Act
    advance(Duration::from_millis(200)).await;

    // Assert
    let result = unwrap_stream(&mut timeout_stream, 100).await;
    assert!(result.is_error());

    Ok(())
}

#[tokio::test]
async fn test_timeout_pending_with_stream_end() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut timeout_stream = stream.timeout(Duration::from_millis(500));

    // Act
    tx.unbounded_send(TokioTimestamped::new(person_alice(), timer.now()))?;

    // Assert
    assert_eq!(
        *unwrap_stream(&mut timeout_stream, 100)
            .await
            .unwrap()
            .value(),
        person_alice()
    );

    assert_no_element_emitted(&mut timeout_stream, 0).await;

    // Act
    drop(tx);

    // Assert
    assert!(timeout_stream.next().await.is_none());

    Ok(())
}

#[tokio::test]
async fn test_timeout_pending_without_values() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();

    // Act
    let mut timeout_stream = stream.timeout(Duration::from_millis(500));

    // Assert
    assert_no_element_emitted(&mut timeout_stream, 0).await;

    // Act
    let timer = TokioTimer;
    pause();
    tx.unbounded_send(TokioTimestamped::new(person_alice(), timer.now()))?;

    // Assert
    assert_eq!(
        *unwrap_stream(&mut timeout_stream, 100)
            .await
            .unwrap()
            .value(),
        person_alice()
    );

    Ok(())
}

#[tokio::test]
async fn test_timeout_returns_pending_while_waiting() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut timeout_stream = stream.timeout(Duration::from_millis(500));

    // Act
    tx.unbounded_send(TokioTimestamped::new(person_alice(), timer.now()))?;

    // Assert
    assert_eq!(
        *unwrap_stream(&mut timeout_stream, 100)
            .await
            .unwrap()
            .value(),
        person_alice()
    );

    assert_no_element_emitted(&mut timeout_stream, 0).await;

    // Act
    advance(Duration::from_millis(300)).await;
    tx.unbounded_send(TokioTimestamped::new(person_bob(), timer.now()))?;

    // Assert
    assert_eq!(
        *unwrap_stream(&mut timeout_stream, 100)
            .await
            .unwrap()
            .value(),
        person_bob()
    );

    Ok(())
}

#[tokio::test]
async fn test_timeout_timer_reset_on_each_emission() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let timed_out = stream.timeout(Duration::from_millis(100));
    let (result_tx, mut result_rx) = unbounded();

    spawn(async move {
        let mut stream = timed_out;
        while let Some(item) = stream.next().await {
            if let StreamItem::Value(val) = item {
                let _ = result_tx.unbounded_send(val.into_inner());
            }
        }
    });

    // Act
    for i in 0..5 {
        advance(Duration::from_millis(80)).await;
        tx.unbounded_send(TokioTimestamped::new(
            if i % 2 == 0 {
                person_alice()
            } else {
                person_bob()
            },
            timer.now(),
        ))?;

        let received = recv_timeout(&mut result_rx, 100).await.unwrap();

        // Assert
        assert_eq!(
            received,
            if i % 2 == 0 {
                person_alice()
            } else {
                person_bob()
            }
        );
    }

    // Act
    advance(Duration::from_millis(100)).await;

    // Assert
    assert_no_recv(&mut result_rx, 100).await;

    Ok(())
}

#[tokio::test]
async fn test_timeout_with_emissions() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let timed_out = stream.timeout(Duration::from_millis(100));
    let (result_tx, mut result_rx) = unbounded();

    spawn(async move {
        let mut stream = timed_out;
        while let Some(item) = stream.next().await {
            if let StreamItem::Value(val) = item {
                let _ = result_tx.unbounded_send(val.into_inner());
            }
        }
    });

    // Act
    tx.unbounded_send(TokioTimestamped::new(person_alice(), timer.now()))?;
    advance(Duration::from_millis(50)).await;

    // Assert
    assert_eq!(
        recv_timeout(&mut result_rx, 1000).await.unwrap(),
        person_alice()
    );

    // Act
    tx.unbounded_send(TokioTimestamped::new(person_bob(), timer.now()))?;
    advance(Duration::from_millis(50)).await;

    // Assert
    assert_eq!(
        recv_timeout(&mut result_rx, 1000).await.unwrap(),
        person_bob()
    );

    // Act
    advance(Duration::from_millis(100)).await;

    // Assert
    assert_no_recv(&mut result_rx, 100).await;

    Ok(())
}

#[tokio::test]
async fn test_timeout_zero_duration() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let timed_out = stream.timeout(Duration::from_millis(0));
    let (result_tx, mut result_rx) = unbounded();

    spawn(async move {
        let mut stream = timed_out;
        while let Some(item) = stream.next().await {
            result_tx.unbounded_send(item).unwrap();
        }
    });

    // Act
    advance(Duration::from_millis(100)).await;

    // Assert
    let result = recv_timeout(&mut result_rx, 100).await.unwrap();
    assert_eq!(result.err().unwrap().to_string(), "Timeout error: Timeout");

    // Act
    let _ = tx.unbounded_send(TokioTimestamped::new(person_alice(), timer.now()));
    advance(Duration::from_millis(100)).await;

    // Assert
    assert_no_recv(&mut result_rx, 100).await;

    Ok(())
}

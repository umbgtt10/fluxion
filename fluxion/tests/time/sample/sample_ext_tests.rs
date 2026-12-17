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
use fluxion_rx::time::sample::sample_ext::SampleExt;
use fluxion_rx::time::tokio_timestamped::TokioTimestamped;
use fluxion_test_utils::helpers::{test_channel, test_channel_with_errors};
use fluxion_test_utils::test_data::TestData;
use fluxion_test_utils::test_receiver_ext::TestReceiverExt;
use fluxion_test_utils::test_stream_ext::TestStreamExt;
use futures::StreamExt;
use futures::channel::mpsc::unbounded;
use std::time::Duration;
use tokio::runtime::Builder;
use tokio::spawn;
use tokio::task::yield_now;
use tokio::time::{advance, pause};

#[test]
fn sample_called_outside_a_runtime_emits_once_polled_inside_one() {
    // Arrange
    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut sampled = stream.sample(Duration::from_millis(100));
    let runtime = Builder::new_current_thread()
        .enable_time()
        .start_paused(true)
        .build()
        .unwrap();

    // Act
    let value = runtime.block_on(async {
        tx.unbounded_send(TokioTimestamped::new(
            TestData::person_alice(),
            TokioTimer.now(),
        ))
        .unwrap();
        sampled.unwrap_next(1000).await
    });

    // Assert
    assert_eq!(*value.unwrap().value(), TestData::person_alice());
}

#[tokio::test]
async fn sample_value_after_empty_periods_leaves_at_the_next_tick() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();
    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let sampled = stream.sample(Duration::from_millis(100));
    let (result_tx, mut result_rx) = unbounded();
    spawn(async move {
        let mut stream = sampled;
        while let Some(item) = stream.next().await {
            let _ = result_tx.unbounded_send(item.unwrap().into_inner());
        }
    });
    yield_now().await;

    // Act
    advance(Duration::from_millis(100)).await;

    // Assert
    result_rx.assert_no_recv(10).await;

    // Act
    advance(Duration::from_millis(90)).await;

    // Assert
    result_rx.assert_no_recv(10).await;

    // Act
    advance(Duration::from_millis(40)).await;
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;

    // Assert
    result_rx.assert_no_recv(10).await;
    assert_eq!(
        result_rx.recv_timeout(1000).await.unwrap(),
        TestData::person_alice()
    );

    Ok(())
}

#[tokio::test]
async fn test_sample_before_map_ordered() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let pipeline = stream
        .sample(Duration::from_millis(100))
        .map_ordered(|item| TokioTimestamped::new(item.value().clone(), item.timestamp()));

    let (result_tx, mut result_rx) = unbounded();

    spawn(async move {
        let mut stream = pipeline;
        while let Some(item) = stream.next().await {
            if let StreamItem::Value(val) = item {
                let _ = result_tx.unbounded_send(val.into_inner());
            }
        }
    });

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;
    advance(Duration::from_millis(50)).await;
    tx.unbounded_send(TokioTimestamped::new(TestData::person_bob(), timer.now()))?;
    advance(Duration::from_millis(50)).await;

    // Assert
    assert_eq!(
        result_rx.recv_timeout(100).await.unwrap(),
        TestData::person_bob()
    );

    Ok(())
}

#[tokio::test]
async fn test_sample_chained_error_propagation() -> Result<()> {
    // Arrange
    pause();

    let (tx, stream) = test_channel_with_errors::<TokioTimestamped<TestData>>();
    let sample_duration = Duration::from_millis(100);

    let pipeline = stream
        .map_ordered(|item| TokioTimestamped::new(item.value().clone(), item.timestamp()))
        .sample(sample_duration);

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
    assert!(matches!(
        result_rx.recv_timeout(100).await.unwrap(),
        StreamItem::Error(e) if e.to_string() == "Stream processing error: Chain Error"
    ));

    Ok(())
}

#[tokio::test]
async fn test_sample_chained_with_combine_with_previous() -> Result<()> {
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
        .sample(Duration::from_millis(100));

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
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;
    advance(Duration::from_millis(50)).await;
    tx.unbounded_send(TokioTimestamped::new(TestData::person_bob(), timer.now()))?;
    advance(Duration::from_millis(50)).await;

    // Assert
    assert_eq!(
        result_rx.recv_timeout(1000).await.unwrap(),
        (Some(TestData::person_alice()), TestData::person_bob())
    );

    // Act
    advance(Duration::from_millis(50)).await;
    tx.unbounded_send(TokioTimestamped::new(
        TestData::person_charlie(),
        timer.now(),
    ))?;
    advance(Duration::from_millis(50)).await;

    // Assert
    assert_eq!(
        result_rx.recv_timeout(1000).await.unwrap(),
        (Some(TestData::person_bob()), TestData::person_charlie())
    );

    Ok(())
}

#[tokio::test]
async fn test_sample_chained_with_map() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let pipeline = stream
        .map_ordered(|item| TokioTimestamped::new(item.value().clone(), item.timestamp()))
        .sample(Duration::from_millis(100));

    let (result_tx, mut result_rx) = unbounded();

    spawn(async move {
        let mut stream = pipeline;
        while let Some(item) = stream.next().await {
            if let StreamItem::Value(val) = item {
                let _ = result_tx.unbounded_send(val.into_inner());
            }
        }
    });

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;
    advance(Duration::from_millis(50)).await;

    tx.unbounded_send(TokioTimestamped::new(TestData::person_bob(), timer.now()))?;
    advance(Duration::from_millis(50)).await;

    // Assert
    assert_eq!(
        result_rx.recv_timeout(1000).await.unwrap(),
        TestData::person_bob()
    );

    Ok(())
}

#[tokio::test]
async fn test_sample_chained_with_scan_ordered() -> Result<()> {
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
        .sample(Duration::from_millis(100));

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
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;
    advance(Duration::from_millis(50)).await;
    tx.unbounded_send(TokioTimestamped::new(TestData::person_bob(), timer.now()))?;
    advance(Duration::from_millis(50)).await;

    // Assert
    assert_eq!(*result_rx.recv_timeout(1000).await.unwrap().value(), 55);

    // Act
    advance(Duration::from_millis(50)).await;
    tx.unbounded_send(TokioTimestamped::new(
        TestData::person_charlie(),
        timer.now(),
    ))?;
    advance(Duration::from_millis(50)).await;

    // Assert
    assert_eq!(*result_rx.recv_timeout(1000).await.unwrap().value(), 90);

    Ok(())
}

#[tokio::test]
async fn test_sample_emits_latest_in_window() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let sampled = stream.sample(Duration::from_millis(100));
    let (result_tx, mut result_rx) = unbounded();

    spawn(async move {
        let mut stream = sampled;
        while let Some(item) = stream.next().await {
            result_tx
                .unbounded_send(item.unwrap().into_inner())
                .unwrap();
        }
    });

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;
    advance(Duration::from_millis(50)).await;
    tx.unbounded_send(TokioTimestamped::new(TestData::person_bob(), timer.now()))?;

    // Assert
    result_rx.assert_no_recv(10).await;

    // Act
    advance(Duration::from_millis(50)).await;

    // Assert
    assert_eq!(
        result_rx.recv_timeout(1000).await.unwrap(),
        TestData::person_bob()
    );

    Ok(())
}

#[tokio::test]
async fn test_sample_multiple_periods_all_pending() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut sampled = stream.sample(Duration::from_millis(500));

    // Act
    for _ in 0..3 {
        advance(Duration::from_millis(500)).await;

        // Assert
        sampled.assert_no_element_emitted(0).await;
    }

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;
    advance(Duration::from_millis(500)).await;

    // Assert
    assert_eq!(
        *sampled.unwrap_next(100).await.unwrap().value(),
        TestData::person_alice()
    );

    Ok(())
}

#[tokio::test]
async fn test_sample_multiple_periods_without_values() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let sampled = stream.sample(Duration::from_millis(100));
    let (result_tx, mut result_rx) = unbounded();

    spawn(async move {
        let mut stream = sampled;
        while let Some(item) = stream.next().await {
            let _ = result_tx.unbounded_send(item.unwrap().into_inner());
        }
    });

    // Act
    advance(Duration::from_millis(100)).await;

    // Assert
    result_rx.assert_no_recv(10).await;

    // Act
    advance(Duration::from_millis(100)).await;

    // Assert
    result_rx.assert_no_recv(10).await;

    // Act
    advance(Duration::from_millis(100)).await;

    // Assert
    result_rx.assert_no_recv(10).await;

    // Act
    advance(Duration::from_millis(50)).await;
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;
    advance(Duration::from_millis(50)).await;

    // Assert
    assert_eq!(
        result_rx.recv_timeout(1000).await.unwrap(),
        TestData::person_alice()
    );

    Ok(())
}

#[tokio::test]
async fn test_sample_no_emission_if_no_value() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let sampled = stream.sample(Duration::from_millis(100));

    let (result_tx, mut result_rx) = unbounded();

    spawn(async move {
        let mut stream = sampled;
        while let Some(item) = stream.next().await {
            let _ = result_tx.unbounded_send(item.unwrap().into_inner());
        }
    });

    // Act
    advance(Duration::from_millis(100)).await;

    // Assert
    result_rx.assert_no_recv(100).await;

    // Act
    advance(Duration::from_millis(50)).await;
    tx.unbounded_send(TokioTimestamped::new(
        TestData::person_charlie(),
        timer.now(),
    ))?;
    advance(Duration::from_millis(50)).await;

    // Assert
    assert_eq!(
        result_rx.recv_timeout(1000).await.unwrap(),
        TestData::person_charlie()
    );

    Ok(())
}

#[tokio::test]
async fn test_sample_pending_then_stream_ends() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut sampled = stream.sample(Duration::from_millis(500));

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;

    // Assert
    sampled.assert_no_element_emitted(0).await;

    // Act
    drop(tx);

    // Assert
    assert!(sampled.next().await.is_none());

    Ok(())
}

#[tokio::test]
async fn test_sample_pending_with_value_updates() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut sampled = stream.sample(Duration::from_millis(500));

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;

    // Assert
    sampled.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(250)).await;
    tx.unbounded_send(TokioTimestamped::new(TestData::person_bob(), timer.now()))?;

    // Assert
    sampled.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(200)).await;
    tx.unbounded_send(TokioTimestamped::new(
        TestData::person_charlie(),
        timer.now(),
    ))?;
    advance(Duration::from_millis(50)).await;

    // Assert
    assert_eq!(
        *sampled.unwrap_next(100).await.unwrap().value(),
        TestData::person_charlie()
    );

    Ok(())
}

#[tokio::test]
async fn test_sample_pending_without_values() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut sampled = stream.sample(Duration::from_millis(500));

    // Act
    advance(Duration::from_millis(500)).await;

    // Assert
    sampled.assert_no_element_emitted(0).await;

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;
    advance(Duration::from_millis(500)).await;

    // Assert
    assert_eq!(
        *sampled.unwrap_next(100).await.unwrap().value(),
        TestData::person_alice()
    );

    Ok(())
}

#[tokio::test]
async fn test_sample_propagates_errors() -> Result<()> {
    // Arrange
    pause();

    let (tx, stream) = test_channel_with_errors::<TokioTimestamped<TestData>>();
    let sampled = stream.sample(Duration::from_millis(100));

    let (result_tx, mut result_rx) = unbounded();

    spawn(async move {
        let mut stream = sampled;
        while let Some(item) = stream.next().await {
            result_tx.unbounded_send(item).unwrap();
        }
    });

    // Act
    let error = FluxionError::stream_error("Test Error");
    tx.unbounded_send(StreamItem::Error(error.clone()))?;

    // Assert
    assert!(matches!(
        result_rx.recv_timeout(100).await.unwrap(),
        StreamItem::Error(e) if e.to_string() == "Stream processing error: Test Error"
    ));

    Ok(())
}

#[tokio::test]
async fn test_sample_returns_pending_while_waiting() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut sampled = stream.sample(Duration::from_millis(500));

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;

    // Assert
    sampled.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(500)).await;

    // Assert
    assert_eq!(
        *sampled.unwrap_next(100).await.unwrap().value(),
        TestData::person_alice()
    );

    Ok(())
}

#[tokio::test]
async fn test_sample_stream_ends_with_pending_value() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let sampled = stream.sample(Duration::from_millis(100));
    let (result_tx, mut result_rx) = unbounded();

    spawn(async move {
        let mut stream = sampled;
        while let Some(item) = stream.next().await {
            let _ = result_tx.unbounded_send(item.unwrap().into_inner());
        }
    });

    // Act - send value mid-period then close stream
    advance(Duration::from_millis(50)).await;
    tx.unbounded_send(TokioTimestamped::new(TestData::person_bob(), timer.now()))?;

    // Drop sender before sample period completes - stream ends with pending value
    drop(tx);

    // Assert - stream ends, pending value is NOT emitted (sample only emits on timer)
    advance(Duration::from_millis(100)).await;
    result_rx.assert_no_recv(100).await;

    Ok(())
}

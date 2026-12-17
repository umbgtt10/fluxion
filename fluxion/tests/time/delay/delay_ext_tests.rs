// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::into_stream::IntoStream;
use fluxion_core::stream_item::StreamItem;
use fluxion_core::timestamped::Timestamped;
use fluxion_rx::runtime::impls::tokio::tokio_timer::TokioTimer;
use fluxion_rx::runtime::timer::Timer;
use fluxion_rx::stream::emit_when::emit_when_ext::EmitWhenExt;
use fluxion_rx::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::stream::merge_with::merged_stream::MergedStream;
use fluxion_rx::time::delay::delay_ext::DelayExt;
use fluxion_rx::time::tokio_timestamped::TokioTimestamped;
use fluxion_test_utils::helpers::{test_channel, test_channel_with_errors};
use fluxion_test_utils::person::Person;
use fluxion_test_utils::test_data::TestData;
use fluxion_test_utils::test_stream_ext::TestStreamExt;
use futures::StreamExt;
use futures::channel::mpsc::unbounded;
use std::time::Duration;
use tokio::spawn;
use tokio::time::{advance, pause};

#[tokio::test]
async fn test_delay_before_map_ordered() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut processed =
        stream
            .delay(Duration::from_secs(1))
            .map_ordered(|item: TokioTimestamped<_>| {
                // Transform Alice to Bob
                let transformed = if *item.value() == TestData::person_alice() {
                    TestData::person_bob()
                } else {
                    item.value().clone()
                };
                TokioTimestamped::new(transformed, item.timestamp())
            });

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;
    advance(Duration::from_millis(100)).await;

    // Assert
    processed.assert_no_element_emitted(100).await;

    // Act
    advance(Duration::from_millis(900)).await;

    // Assert
    assert_eq!(
        *processed.unwrap_next(100).await.unwrap().value(),
        TestData::person_bob()
    );

    Ok(())
}

#[tokio::test]
async fn test_delay_chaining_with_filter_ordered() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut processed = stream
        .filter_ordered(|data: &_| {
            *data == TestData::person_alice() || *data == TestData::person_charlie()
        })
        .delay(Duration::from_secs(1));

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;
    advance(Duration::from_millis(100)).await;
    processed.assert_no_element_emitted(100).await;
    advance(Duration::from_millis(900)).await;

    // Assert
    assert_eq!(
        *processed.unwrap_next(100).await.unwrap().value(),
        TestData::person_alice()
    );

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_bob(), timer.now()))?;
    tx.unbounded_send(TokioTimestamped::new(
        TestData::person_charlie(),
        timer.now(),
    ))?;
    advance(Duration::from_millis(100)).await;

    // Assert
    processed.assert_no_element_emitted(100).await;

    // Act
    advance(Duration::from_millis(1000)).await;

    // Assert
    assert_eq!(
        *processed.unwrap_next(100).await.unwrap().value(),
        TestData::person_charlie()
    );

    Ok(())
}

#[tokio::test]
async fn test_delay_chaining_with_map_ordered() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut processed = stream
        .map_ordered(|item: TokioTimestamped<_>| {
            // Transform Alice to Bob
            let transformed = if *item.value() == TestData::person_alice() {
                TestData::person_bob()
            } else {
                item.value().clone()
            };
            TokioTimestamped::new(transformed, item.timestamp())
        })
        .delay(Duration::from_secs(1));

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;
    advance(Duration::from_millis(100)).await;
    processed.assert_no_element_emitted(100).await;
    advance(Duration::from_millis(900)).await;

    // Assert
    assert_eq!(
        *processed.unwrap_next(100).await.unwrap().value(),
        TestData::person_bob()
    );

    // Act
    tx.unbounded_send(TokioTimestamped::new(
        TestData::person_charlie(),
        timer.now(),
    ))?;
    advance(Duration::from_millis(100)).await;

    // Assert
    processed.assert_no_element_emitted(100).await;

    // Act
    advance(Duration::from_millis(900)).await;

    // Assert
    assert_eq!(
        *processed.unwrap_next(100).await.unwrap().value(),
        TestData::person_charlie()
    );

    Ok(())
}

#[tokio::test]
async fn test_delay_errors_pass_through() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel_with_errors::<TokioTimestamped<TestData>>();
    let mut delayed = stream.delay(Duration::from_secs(1));

    // Act
    tx.unbounded_send(StreamItem::Value(TokioTimestamped::new(
        TestData::person_alice(),
        timer.now(),
    )))?;
    advance(Duration::from_millis(100)).await;
    delayed.assert_no_element_emitted(100).await;
    advance(Duration::from_millis(900)).await;

    // Assert
    assert_eq!(
        *delayed.unwrap_next(100).await.unwrap().value(),
        TestData::person_alice()
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("test error")))?;

    // Assert
    assert!(matches!(
        delayed.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(TokioTimestamped::new(
        TestData::person_bob(),
        timer.now(),
    )))?;
    advance(Duration::from_millis(100)).await;

    // Assert
    delayed.assert_no_element_emitted(100).await;

    // Act
    advance(Duration::from_millis(900)).await;

    // Assert
    assert_eq!(
        *delayed.unwrap_next(100).await.unwrap().value(),
        TestData::person_bob()
    );

    Ok(())
}

#[tokio::test]
async fn test_delay_multiple_errors_with_values_in_flight() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel_with_errors::<TokioTimestamped<TestData>>();
    let mut delayed = stream.delay(Duration::from_secs(1));

    // Act
    tx.unbounded_send(StreamItem::Value(TokioTimestamped::new(
        TestData::person_alice(),
        timer.now(),
    )))?;

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error 1")))?;

    // Assert
    assert!(matches!(
        delayed.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(TokioTimestamped::new(
        TestData::person_bob(),
        timer.now(),
    )))?;

    advance(Duration::from_millis(200)).await;

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error 2")))?;

    // Assert
    assert!(matches!(
        delayed.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    // Advance remaining time - Alice should still emit (error doesn't cancel in-flight)
    // Note: Alice's delay sleep was created at t=0 when we first polled for error 1
    // So we need to advance to t=1000 for the 1000ms sleep to complete
    advance(Duration::from_millis(800)).await; // t=200 + 800 = 1000
    assert_eq!(
        *delayed.unwrap_next(100).await.unwrap().value(),
        TestData::person_alice()
    );

    // Advance for Bob
    // Bob's delay sleep was created at t=200 when we polled for error 2
    // So we need to advance to t=1200 for Bob's 1000ms sleep to complete
    // We're currently at t=1000, so advance 200ms
    advance(Duration::from_millis(200)).await; // t=1000 + 200 = 1200
    assert_eq!(
        *delayed.unwrap_next(100).await.unwrap().value(),
        TestData::person_bob()
    );

    // Assert
    Ok(())
}

#[tokio::test]
async fn test_delay_pending_until_upstream_ends() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut delayed = stream.delay(Duration::from_millis(500));

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;
    drop(tx);

    // Assert
    delayed.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(500)).await;

    // Assert
    assert_eq!(
        *delayed.unwrap_next(100).await.unwrap().value(),
        TestData::person_alice()
    );

    assert!(delayed.next().await.is_none());

    Ok(())
}

#[tokio::test]
async fn test_delay_pending_with_multiple_in_flight() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut delayed = stream.delay(Duration::from_millis(500));

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;
    advance(Duration::from_millis(100)).await;
    tx.unbounded_send(TokioTimestamped::new(TestData::person_bob(), timer.now()))?;

    // Assert
    delayed.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(400)).await;

    // Assert
    assert_eq!(
        *delayed.unwrap_next(100).await.unwrap().value(),
        TestData::person_alice()
    );

    // Act
    advance(Duration::from_millis(100)).await;

    // Assert
    assert_eq!(
        *delayed.unwrap_next(100).await.unwrap().value(),
        TestData::person_bob()
    );

    Ok(())
}

#[tokio::test]
async fn test_delay_pending_without_values() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();

    // Act
    let mut delayed = stream.delay(Duration::from_millis(500));

    // Assert
    delayed.assert_no_element_emitted(0).await;

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;

    // Assert
    delayed.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(500)).await;

    // Assert
    assert_eq!(
        *delayed.unwrap_next(100).await.unwrap().value(),
        TestData::person_alice()
    );

    Ok(())
}

#[tokio::test]
async fn test_delay_preserves_order() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let delayed = stream.delay(Duration::from_millis(10));

    let count = 100;
    let (result_tx, mut result_rx) = unbounded();

    // Spawn a task to drive the stream
    spawn(async move {
        let mut stream = delayed;
        while let Some(item) = stream.next().await {
            result_tx
                .unbounded_send(item.unwrap().into_inner())
                .unwrap();
        }
    });

    // Act
    for i in 0..count {
        tx.unbounded_send(TokioTimestamped::new(
            TestData::Person(Person {
                name: format!("Person_{}", i),
                age: i as u32,
            }),
            timer.now(),
        ))?;
    }
    // Drop tx to signal end of stream
    drop(tx);

    // Advance time to ensure all delays expire
    advance(Duration::from_millis(100)).await;

    // Assert
    let mut results = Vec::with_capacity(count as usize);
    while let Some(item) = result_rx.next().await {
        results.push(item);
    }

    assert_eq!(results.len(), count as usize);

    for i in 0..count {
        let expected = TestData::Person(Person {
            name: format!("Person_{}", i),
            age: i as u32,
        });
        assert_eq!(
            results[i as usize], expected,
            "Order mismatch at index {}",
            i
        );
    }

    Ok(())
}

#[tokio::test]
async fn test_delay_returns_pending_while_waiting() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut delayed = stream.delay(Duration::from_millis(500));

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;

    // Assert
    delayed.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(500)).await;

    // Assert
    assert_eq!(
        *delayed.unwrap_next(100).await.unwrap().value(),
        TestData::person_alice()
    );

    Ok(())
}

#[tokio::test]
async fn test_delay_with_instant_timestamped() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut delayed = stream.delay(Duration::from_secs(1));

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;
    advance(Duration::from_millis(100)).await;
    delayed.assert_no_element_emitted(100).await;
    advance(Duration::from_millis(900)).await;

    // Assert
    assert_eq!(
        *delayed.unwrap_next(100).await.unwrap().value(),
        TestData::person_alice()
    );

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_bob(), timer.now()))?;
    advance(Duration::from_millis(100)).await;

    // Assert
    delayed.assert_no_element_emitted(100).await;

    // Act
    advance(Duration::from_millis(900)).await;

    // Assert
    assert_eq!(
        *delayed.unwrap_next(100).await.unwrap().value(),
        TestData::person_bob()
    );

    Ok(())
}

#[tokio::test]
async fn test_emit_when_delay_error_propagation() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx_source, source) = test_channel_with_errors::<TokioTimestamped<TestData>>();
    let (tx_filter, filter) = test_channel_with_errors::<TokioTimestamped<TestData>>();
    let mut processed = source
        .emit_when(filter, |_| true)
        .delay(Duration::from_millis(200));

    // Act
    tx_filter.unbounded_send(StreamItem::Value(TokioTimestamped::new(
        TestData::person_bob(),
        timer.now(),
    )))?;
    tx_source.unbounded_send(StreamItem::Value(TokioTimestamped::new(
        TestData::person_alice(),
        timer.now(),
    )))?;
    processed.assert_no_element_emitted(0).await;

    let error = FluxionError::stream_error("filter error");
    tx_filter.unbounded_send(StreamItem::Error(error.clone()))?;

    // Assert
    assert_eq!(
        processed.unwrap_next(100).await.err().unwrap().to_string(),
        error.to_string()
    );

    // Act
    advance(Duration::from_millis(200)).await;

    // Assert
    assert_eq!(
        *processed.unwrap_next(100).await.unwrap().value(),
        TestData::person_alice()
    );

    Ok(())
}

#[tokio::test]
async fn test_merge_with_then_delay() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx1, stream1) = test_channel::<TokioTimestamped<TestData>>();
    let (tx2, stream2) = test_channel::<TokioTimestamped<TestData>>();
    let mut processed = MergedStream::seed::<TokioTimestamped<TestData>>(0)
        .merge_with(stream1, |value, state| {
            *state += 1;
            value // Pass through
        })
        .merge_with(stream2, |value, state| {
            *state += 1;
            value // Pass through
        })
        .into_stream()
        .delay(Duration::from_millis(200));

    // Act
    tx1.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;
    processed.assert_no_element_emitted(0).await;
    advance(Duration::from_millis(100)).await;

    // Assert
    processed.assert_no_element_emitted(0).await;

    // Act
    tx2.unbounded_send(TokioTimestamped::new(TestData::person_bob(), timer.now()))?;
    advance(Duration::from_millis(100)).await;

    // Assert
    assert_eq!(
        *processed.unwrap_next(100).await.unwrap().value(),
        TestData::person_alice()
    );
    processed.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(100)).await;

    // Assert
    assert_eq!(
        *processed.unwrap_next(100).await.unwrap().value(),
        TestData::person_bob()
    );

    Ok(())
}

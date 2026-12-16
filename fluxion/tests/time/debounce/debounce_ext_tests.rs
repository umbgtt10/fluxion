// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::runtime::impls::tokio::tokio_timer::TokioTimer;
use fluxion_rx::runtime::timer::Timer;
use fluxion_rx::stream::combine_latest::combine_latest_ext::CombineLatestExt;
use fluxion_rx::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::stream::take_latest_when::take_latest_when_ext::TakeLatestWhenExt;
use fluxion_rx::time::debounce::debounce_ext::DebounceExt;
use fluxion_rx::time::delay::delay_ext::DelayExt;
use fluxion_rx::time::tokio_timestamped::TokioTimestamped;
use fluxion_test_utils::helpers::{test_channel, test_channel_with_errors};
use fluxion_test_utils::test_data::TestData;
use fluxion_test_utils::test_stream_ext::TestStreamExt;
use futures::StreamExt;
use std::time::Duration;
use tokio::time::{advance, pause};

#[tokio::test]
async fn test_combine_latest_then_debounce() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx1, stream1) = test_channel::<TokioTimestamped<TestData>>();
    let (tx2, stream2) = test_channel::<TokioTimestamped<TestData>>();
    let mut processed = stream1
        .combine_latest(vec![stream2], |_| true)
        .map_ordered(|state| {
            let ts = state.timestamp();
            TokioTimestamped::new(state, ts)
        })
        .debounce(Duration::from_millis(500));

    // Act
    tx1.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;
    tx2.unbounded_send(TokioTimestamped::new(TestData::person_bob(), timer.now()))?;

    // Assert
    processed.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(200)).await;
    tx1.unbounded_send(TokioTimestamped::new(
        TestData::person_charlie(),
        timer.now(),
    ))?;

    // Assert
    processed.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(300)).await;

    // Assert
    processed.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(200)).await;

    // Assert
    let item = processed.unwrap_next(100).await.unwrap();
    let values = item.value().values();
    assert_eq!(values[0], TestData::person_charlie());
    assert_eq!(values[1], TestData::person_bob());

    Ok(())
}

#[tokio::test]
async fn test_debounce_before_map_ordered() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();

    let mut processed =
        stream
            .debounce(Duration::from_millis(500))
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

    // Assert
    processed.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(200)).await;
    tx.unbounded_send(TokioTimestamped::new(
        TestData::person_charlie(),
        timer.now(),
    ))?;

    // Assert
    processed.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(300)).await;

    // Assert
    processed.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(200)).await;

    // Assert
    assert_eq!(
        *processed.unwrap_next(100).await.unwrap().value(),
        TestData::person_charlie()
    );

    Ok(())
}

#[tokio::test]
async fn test_debounce_chaining_with_filter_ordered() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();

    let mut processed = stream
        .filter_ordered(|data: &_| {
            *data == TestData::person_alice() || *data == TestData::person_charlie()
        })
        .debounce(Duration::from_millis(500));

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;

    // Assert
    processed.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(100)).await;
    tx.unbounded_send(TokioTimestamped::new(TestData::person_bob(), timer.now()))?;

    // Assert
    processed.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(100)).await;
    tx.unbounded_send(TokioTimestamped::new(
        TestData::person_charlie(),
        timer.now(),
    ))?;

    // Assert
    processed.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(300)).await;

    // Assert
    processed.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(200)).await;

    // Assert
    assert_eq!(
        *processed.unwrap_next(100).await.unwrap().value(),
        TestData::person_charlie()
    );

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;

    // Assert
    processed.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(200)).await;
    tx.unbounded_send(TokioTimestamped::new(TestData::person_bob(), timer.now()))?;

    // Assert
    processed.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(300)).await;

    // Assert
    assert_eq!(
        *processed.unwrap_next(100).await.unwrap().value(),
        TestData::person_alice()
    );

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;

    // Assert
    processed.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(500)).await;

    // Assert
    assert_eq!(
        *processed.unwrap_next(100).await.unwrap().value(),
        TestData::person_alice()
    );

    Ok(())
}

#[tokio::test]
async fn test_debounce_chaining_with_map_ordered() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();

    let mut processed = stream
        .map_ordered(|item: TokioTimestamped<_>| {
            let transformed = if *item.value() == TestData::person_alice() {
                TestData::person_bob()
            } else {
                item.value().clone()
            };
            TokioTimestamped::new(transformed, item.timestamp())
        })
        .debounce(Duration::from_millis(500));

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;

    // Assert
    processed.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(200)).await;
    tx.unbounded_send(TokioTimestamped::new(
        TestData::person_charlie(),
        timer.now(),
    ))?;

    // Assert
    processed.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(300)).await;

    // Assert
    processed.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(200)).await;

    // Assert
    assert_eq!(
        *processed.unwrap_next(100).await.unwrap().value(),
        TestData::person_charlie()
    );

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;

    // Assert
    processed.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(500)).await;

    // Assert
    assert_eq!(
        *processed.unwrap_next(100).await.unwrap().value(),
        TestData::person_bob()
    );

    Ok(())
}

#[tokio::test]
async fn test_debounce_emits_after_quiet_period() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut debounced = stream.debounce(Duration::from_millis(500));

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;

    // Assert
    debounced.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(100)).await;

    // Assert
    debounced.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(300)).await;

    // Assert
    debounced.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(100)).await;

    // Assert
    assert_eq!(
        *debounced.unwrap_next(100).await.unwrap().value(),
        TestData::person_alice()
    );

    Ok(())
}

#[tokio::test]
async fn test_debounce_emits_pending_on_stream_end() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut debounced = stream.debounce(Duration::from_millis(500));

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;
    advance(Duration::from_millis(200)).await;

    // Assert
    debounced.assert_no_element_emitted(0).await;

    // Act
    drop(tx);

    // Assert
    assert_eq!(
        *debounced.unwrap_next(100).await.unwrap().value(),
        TestData::person_alice()
    );

    Ok(())
}

#[tokio::test]
async fn test_debounce_error_discards_pending() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel_with_errors::<TokioTimestamped<TestData>>();
    let mut debounced = stream.debounce(Duration::from_millis(500));

    // Act
    tx.unbounded_send(StreamItem::Value(TokioTimestamped::new(
        TestData::person_alice(),
        timer.now(),
    )))?;
    advance(Duration::from_millis(200)).await;
    tx.unbounded_send(StreamItem::Value(TokioTimestamped::new(
        TestData::person_bob(),
        timer.now(),
    )))?;
    advance(Duration::from_millis(200)).await;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("test error")))?;

    // Assert
    assert!(matches!(
        debounced.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    advance(Duration::from_millis(500)).await;

    // Assert
    debounced.assert_no_element_emitted(100).await;

    Ok(())
}

#[tokio::test]
async fn test_debounce_errors_pass_through() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel_with_errors::<TokioTimestamped<TestData>>();
    let mut debounced = stream.debounce(Duration::from_millis(500));

    // Act
    tx.unbounded_send(StreamItem::Value(TokioTimestamped::new(
        TestData::person_alice(),
        timer.now(),
    )))?;

    // Assert
    debounced.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(300)).await;

    // Assert
    debounced.assert_no_element_emitted(0).await;

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("test error")))?;

    // Assert
    assert!(matches!(
        debounced.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    advance(Duration::from_millis(300)).await;

    // Assert
    debounced.assert_no_element_emitted(0).await;

    // Act
    tx.unbounded_send(StreamItem::Value(TokioTimestamped::new(
        TestData::person_bob(),
        timer.now(),
    )))?;

    // Assert
    debounced.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(300)).await;

    // Assert
    debounced.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(200)).await;

    // Assert
    assert_eq!(
        *debounced.unwrap_next(100).await.unwrap().value(),
        TestData::person_bob()
    );

    Ok(())
}

#[tokio::test]
async fn test_debounce_multiple_resets() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut debounced = stream.debounce(Duration::from_millis(500));

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;
    advance(Duration::from_millis(100)).await;
    tx.unbounded_send(TokioTimestamped::new(TestData::person_bob(), timer.now()))?;
    advance(Duration::from_millis(100)).await;
    tx.unbounded_send(TokioTimestamped::new(
        TestData::person_charlie(),
        timer.now(),
    ))?;
    advance(Duration::from_millis(100)).await;

    // Assert
    debounced.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(400)).await;

    // Assert
    assert_eq!(
        *debounced.unwrap_next(100).await.unwrap().value(),
        TestData::person_charlie()
    );

    Ok(())
}

#[tokio::test]
async fn test_debounce_pending_then_new_value_resets() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut debounced = stream.debounce(Duration::from_millis(500));

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;

    // Assert
    debounced.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(300)).await;
    tx.unbounded_send(TokioTimestamped::new(TestData::person_bob(), timer.now()))?;

    // Assert
    debounced.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(300)).await;

    // Assert
    debounced.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(200)).await;

    // Assert
    assert_eq!(
        *debounced.unwrap_next(100).await.unwrap().value(),
        TestData::person_bob()
    );

    Ok(())
}

#[tokio::test]
async fn test_debounce_pending_with_stream_end() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut debounced = stream.debounce(Duration::from_millis(500));

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;

    // Assert
    debounced.assert_no_element_emitted(0).await;

    // Act
    drop(tx);

    // Assert
    assert_eq!(
        *debounced.unwrap_next(100).await.unwrap().value(),
        TestData::person_alice()
    );

    assert!(debounced.next().await.is_none());

    Ok(())
}

#[tokio::test]
async fn test_debounce_pending_without_timer() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();

    // Act
    let mut debounced = stream.debounce(Duration::from_millis(500));

    // Assert
    debounced.assert_no_element_emitted(0).await;

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;

    // Assert
    debounced.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(500)).await;

    // Assert
    assert_eq!(
        *debounced.unwrap_next(100).await.unwrap().value(),
        TestData::person_alice()
    );

    Ok(())
}

#[tokio::test]
async fn test_debounce_resets_on_new_value() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut debounced = stream.debounce(Duration::from_millis(500));

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;
    advance(Duration::from_millis(300)).await;

    // Assert
    debounced.assert_no_element_emitted(0).await;

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_bob(), timer.now()))?;

    // Assert
    debounced.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(300)).await;

    // Assert
    debounced.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(200)).await;

    // Assert
    assert_eq!(
        *debounced.unwrap_next(100).await.unwrap().value(),
        TestData::person_bob()
    );

    Ok(())
}

#[tokio::test]
async fn test_debounce_returns_pending_while_waiting() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut debounced = stream.debounce(Duration::from_millis(500));

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;

    // Assert
    debounced.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(500)).await;

    // Assert
    assert_eq!(
        *debounced.unwrap_next(100).await.unwrap().value(),
        TestData::person_alice()
    );

    Ok(())
}

#[tokio::test]
async fn test_debounce_stream_ends_without_pending() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut debounced = stream.debounce(Duration::from_millis(500));

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;
    advance(Duration::from_millis(500)).await;

    // Assert
    assert_eq!(
        *debounced.next().await.unwrap().unwrap().value(),
        TestData::person_alice()
    );

    // Act
    drop(tx);

    // Assert
    assert!(debounced.next().await.is_none());

    Ok(())
}

#[tokio::test]
async fn test_debounce_then_delay() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut processed = stream
        .debounce(Duration::from_millis(300))
        .delay(Duration::from_millis(200));

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;

    // Assert
    processed.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(100)).await;
    tx.unbounded_send(TokioTimestamped::new(TestData::person_bob(), timer.now()))?;

    // Assert
    processed.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(200)).await;

    // Assert
    processed.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(100)).await;

    // Assert
    processed.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(200)).await;

    // Assert
    assert_eq!(
        *processed.unwrap_next(100).await.unwrap().value(),
        TestData::person_bob()
    );

    Ok(())
}

#[tokio::test]
async fn test_debounce_zero_duration() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut debounced = stream.debounce(Duration::from_millis(0));

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;

    // Assert
    assert_eq!(
        *debounced.unwrap_next(100).await.unwrap().value(),
        TestData::person_alice()
    );

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_bob(), timer.now()))?;
    tx.unbounded_send(TokioTimestamped::new(
        TestData::person_charlie(),
        timer.now(),
    ))?;

    // Assert
    assert_eq!(
        *debounced.unwrap_next(100).await.unwrap().value(),
        TestData::person_charlie()
    );

    Ok(())
}

#[tokio::test]
async fn test_delay_then_debounce() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut processed = stream
        .delay(Duration::from_millis(200))
        .debounce(Duration::from_millis(300));

    // Act
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))?;

    // Assert
    processed.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(100)).await;
    tx.unbounded_send(TokioTimestamped::new(TestData::person_bob(), timer.now()))?;
    advance(Duration::from_millis(200)).await;

    // Assert
    processed.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(100)).await;

    // Assert
    processed.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(300)).await;

    // Assert
    assert_eq!(
        *processed.unwrap_next(100).await.unwrap().value(),
        TestData::person_alice()
    );

    Ok(())
}

#[tokio::test]
async fn test_take_latest_when_debounce_error_propagation() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx_source, source) = test_channel_with_errors::<TokioTimestamped<TestData>>();
    let (tx_trigger, trigger) = test_channel_with_errors::<TokioTimestamped<TestData>>();
    let mut processed = source
        .take_latest_when(trigger, |_| true)
        .debounce(Duration::from_millis(500));

    // Act
    tx_source.unbounded_send(StreamItem::Value(TokioTimestamped::new(
        TestData::person_alice(),
        timer.now(),
    )))?;
    let error = FluxionError::stream_error("trigger error");
    tx_trigger.unbounded_send(StreamItem::Error(error.clone()))?;

    // Assert
    assert_eq!(
        processed.unwrap_next(100).await.err().unwrap().to_string(),
        error.to_string()
    );

    // Act
    tx_trigger.unbounded_send(StreamItem::Value(TokioTimestamped::new(
        TestData::person_bob(),
        timer.now(),
    )))?;

    // Assert
    processed.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(500)).await;

    // Assert
    assert_eq!(
        *processed.unwrap_next(100).await.unwrap().value(),
        TestData::person_alice()
    );

    Ok(())
}

// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

//! Error propagation tests for `emit_when` operator.

use anyhow::Result;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::stream::emit_when::emit_when_ext::EmitWhenExt;
use fluxion_test_utils::{
    helpers::{test_channel_with_errors, unwrap_stream},
    sequenced::Sequenced,
};
use futures::StreamExt;
use tokio::time::sleep;
use tokio::time::Duration;

#[tokio::test]
async fn test_emit_when_alternating_false_conditions() -> Result<()> {
    // Arrange
    // Test alternating between passing and failing conditions
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<i32>>();
    let (filter_tx, filter_stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result =
        source_stream.emit_when(filter_stream, |state| state.values()[0] > state.values()[1]);

    // Act
    // Setup
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 1)))?;
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(5, 2)))?;

    // Assert
    // Should emit (10 > 5)
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(_)
    ));

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(3, 3)))?;

    // Should NOT emit (3 > 5 = false)
    sleep(Duration::from_millis(50)).await;

    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(20, 4)))?;

    // Assert
    // Should emit (20 > 5)
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(_)
    ));

    // Act
    drop(source_tx);
    drop(filter_tx);

    // Assert
    Ok(())
}

#[tokio::test]
async fn test_emit_when_both_streams_have_errors() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<i32>>();
    let (filter_tx, filter_stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result =
        source_stream.emit_when(filter_stream, |state| state.values()[0] > state.values()[1]);

    // Act
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(5, 1)))?;
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 2)))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(_)
    ));

    // Error from source
    source_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "Source error",
    )))?;

    let result2 = result.next().await.unwrap();
    assert!(matches!(result2, StreamItem::Error(_)));

    // Error from filter
    filter_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "Filter error",
    )))?;

    let result3 = result.next().await.unwrap();
    assert!(matches!(result3, StreamItem::Error(_)));

    drop(source_tx);
    drop(filter_tx);

    Ok(())
}

#[tokio::test]
async fn test_emit_when_error_before_filter_ready() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<i32>>();
    let (filter_tx, filter_stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result =
        source_stream.emit_when(filter_stream, |state| state.values()[0] > state.values()[1]);

    // Act
    source_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Early error")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Continue
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(5, 2)))?;
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 1)))?;
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(_)
    ));

    drop(source_tx);
    drop(filter_tx);

    Ok(())
}

#[tokio::test]
async fn test_emit_when_filter_returns_false_on_filter_update() -> Result<()> {
    // Arrange
    // This tests the branch where filter updates causing condition to become false
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<i32>>();
    let (filter_tx, filter_stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result =
        source_stream.emit_when(filter_stream, |state| state.values()[0] > state.values()[1]);

    // Act
    // Setup initial state: source=10, filter=5 (passes)
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 1)))?;
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(5, 2)))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(_)
    ));

    // Act
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(20, 3)))?;

    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(8, 4)))?;

    // Assert
    // Should emit
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(_)
    ));

    // Act
    drop(source_tx);
    drop(filter_tx);

    // Assert
    Ok(())
}

#[tokio::test]
async fn test_emit_when_filter_returns_false_on_source_update() -> Result<()> {
    // Arrange
    // This tests the branch where source updates but filter condition is false
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<i32>>();
    let (filter_tx, filter_stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result =
        source_stream.emit_when(filter_stream, |state| state.values()[0] > state.values()[1]);

    // Act
    // Setup: filter value
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(50, 1)))?;

    // Source value less than filter - should NOT emit
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 2)))?;

    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(100, 3)))?;

    // Assert
    // Only this should emit
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(_)
    ));

    // Act
    drop(source_tx);
    drop(filter_tx);

    // Assert
    Ok(())
}

#[tokio::test]
async fn test_emit_when_multiple_filter_updates_no_source() -> Result<()> {
    // Arrange
    // Test multiple filter updates before source emits
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<i32>>();
    let (filter_tx, filter_stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result =
        source_stream.emit_when(filter_stream, |state| state.values()[0] > state.values()[1]);

    // Act
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(5, 1)))?;
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 2)))?;
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(3, 3)))?;

    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(15, 4)))?;

    // Assert
    // Should emit (15 > 3)
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(_)
    ));

    // Act
    drop(source_tx);
    drop(filter_tx);

    // Assert
    Ok(())
}

#[tokio::test]
async fn test_emit_when_predicate_continues_after_error() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<i32>>();
    let (filter_tx, filter_stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result =
        source_stream.emit_when(filter_stream, |state| state.values()[0] > state.values()[1]);

    // Act
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(15, 1)))?;

    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 2)))?;

    source_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(25, 4)))?;
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(30, 5)))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(_)
    ));

    // Act
    drop(source_tx);
    drop(filter_tx);

    // Assert
    Ok(())
}

#[tokio::test]
async fn test_emit_when_propagates_filter_error() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<i32>>();
    let (filter_tx, filter_stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result =
        source_stream.emit_when(filter_stream, |state| state.values()[0] > state.values()[1]);

    // Act
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(5, 1)))?;

    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 2)))?;

    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(_)
    ));

    filter_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "Filter error",
    )))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(15, 4)))?;
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(20, 3)))?;

    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(_)
    ));

    drop(source_tx);
    drop(filter_tx);

    Ok(())
}

#[tokio::test]
async fn test_emit_when_propagates_source_error() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<i32>>();
    let (filter_tx, filter_stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result =
        source_stream.emit_when(filter_stream, |state| state.values()[0] > state.values()[1]);

    // Act
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(15, 1)))?;

    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 2)))?;

    source_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "Source error",
    )))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(30, 3)))?;
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(_)
    ));

    drop(source_tx);
    drop(filter_tx);

    Ok(())
}

#[tokio::test]
async fn test_emit_when_source_none_on_filter_update() -> Result<()> {
    // Arrange
    // This tests the branch where filter updates but source hasn't emitted yet
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<i32>>();
    let (filter_tx, filter_stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result =
        source_stream.emit_when(filter_stream, |state| state.values()[0] > state.values()[1]);

    // Act
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(5, 1)))?;

    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 2)))?;

    // Assert
    // Now it should emit
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(_)
    ));

    // Act
    drop(source_tx);
    drop(filter_tx);

    // Assert
    Ok(())
}

#[tokio::test]
async fn test_emit_when_source_none_on_source_update() -> Result<()> {
    // Arrange
    // This tests an edge case that shouldn't normally occur, but ensures robustness
    // When source updates, it sets source to Some, so this tests the initial state
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<i32>>();
    let (filter_tx, filter_stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result =
        source_stream.emit_when(filter_stream, |state| state.values()[0] > state.values()[1]);

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 1)))?;

    // Now send filter
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(5, 2)))?;

    // Assert
    // Should emit now
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(_)
    ));

    // Act
    drop(source_tx);
    drop(filter_tx);

    // Assert
    Ok(())
}

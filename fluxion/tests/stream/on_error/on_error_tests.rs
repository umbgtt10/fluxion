// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

//! Tests for the `on_error` operator implementing Chain of Responsibility pattern.

use anyhow::Result;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::fluxion_mutex::Mutex;
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::stream::on_error::on_error_ext::OnErrorExt;
use fluxion_test_utils::{
    helpers::{
        assert_no_element_emitted, assert_stream_ended, test_channel_with_errors, unwrap_stream,
        unwrap_value,
    },
    sequenced::Sequenced,
};
use std::sync::Arc;

#[tokio::test]
async fn test_on_error_chain_of_responsibility() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream
        .on_error(|err| err.to_string().contains("validation"))
        .on_error(|err| err.to_string().contains("network"))
        .on_error(|err| err.to_string().contains("timeout"));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "validation failed",
    )))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "network timeout",
    )))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "timeout occurred",
    )))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(1)))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value,
        1
    );

    // Act
    drop(tx);

    // Assert
    assert_stream_ended(&mut result, 500).await;

    Ok(())
}

#[tokio::test]
async fn test_on_error_conditional_based_on_error_content() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.on_error(|err| err.to_string().contains("transient"));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "transient network error",
    )))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "permanent failure",
    )))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(1)))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value,
        1
    );

    // Act
    drop(tx);

    // Assert
    assert_stream_ended(&mut result, 500).await;

    Ok(())
}

#[tokio::test]
async fn test_on_error_consumes_all_errors() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.on_error(|_err| true);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(1)))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value,
        1
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("user error")))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(2)))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value,
        2
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "stream error",
    )))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(3)))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value,
        3
    );

    Ok(())
}

#[tokio::test]
async fn test_on_error_continues_after_consumed_error() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.on_error(|_| true);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(1)))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value,
        1
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error1")))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(2)))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value,
        2
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error2")))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(3)))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value,
        3
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error3")))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(4)))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value,
        4
    );

    // Act
    drop(tx);

    // Assert
    assert_stream_ended(&mut result, 500).await;

    Ok(())
}

#[tokio::test]
async fn test_on_error_empty_stream() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.on_error(|_| true);

    // Act & Assert
    drop(tx);

    assert_stream_ended(&mut result, 500).await;

    Ok(())
}

#[tokio::test]
async fn test_on_error_multiple_consecutive_errors() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.on_error(|err| err.to_string().contains("user"));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("user error1")))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("user error2")))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "network error3",
    )))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("user error4")))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(99)))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value,
        99
    );

    // Act
    drop(tx);

    // Assert
    assert_stream_ended(&mut result, 500).await;

    Ok(())
}

#[tokio::test]
async fn test_on_error_only_errors_stream() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.on_error(|_| true);

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error1")))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error2")))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error3")))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    drop(tx);

    // Assert
    assert_stream_ended(&mut result, 500).await;

    Ok(())
}

#[tokio::test]
async fn test_on_error_partial_chain() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream
        .on_error(|err| err.to_string().contains("validation"))
        .on_error(|err| err.to_string().contains("mutex"));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "validation failed",
    )))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "network error",
    )))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "mutex poisoned",
    )))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(42)))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value,
        42
    );

    // Act
    drop(tx);

    // Assert
    assert_stream_ended(&mut result, 500).await;

    Ok(())
}

#[tokio::test]
async fn test_on_error_preserves_value_order() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.on_error(|_| true);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 1)))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value,
        1
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error")))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(2, 2)))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value,
        2
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error")))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(3, 3)))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value,
        3
    );

    // Act
    drop(tx);

    // Assert
    assert_stream_ended(&mut result, 500).await;

    Ok(())
}

#[tokio::test]
async fn test_on_error_propagates_all_errors() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.on_error(|_err| false);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(1)))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value,
        1
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error1")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(2)))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value,
        2
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error2")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    Ok(())
}

#[tokio::test]
async fn test_on_error_selective_by_message_content() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.on_error(|err| err.to_string().contains("user"));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(1)))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value,
        1
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("user error")))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "network error",
    )))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(2)))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value,
        2
    );

    Ok(())
}

#[tokio::test]
async fn test_on_error_three_level_chain() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream
        .on_error(|err| err.to_string().contains("level1"))
        .on_error(|err| err.to_string().contains("level2"))
        .on_error(|_| true); // Catch-all

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "level1 error",
    )))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "level2 error",
    )))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("other error")))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(100)))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value,
        100
    );

    // Act
    drop(tx);

    // Assert
    assert_stream_ended(&mut result, 500).await;

    Ok(())
}

#[tokio::test]
async fn test_on_error_with_side_effects() -> Result<()> {
    // Arrange
    let error_log = Arc::new(Mutex::new(Vec::new()));
    let error_log_clone = Arc::clone(&error_log);

    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.on_error(move |err| {
        error_log_clone.lock().push(err.to_string());
        true // Consume after logging
    });

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(1)))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value,
        1
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error1")))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error2")))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(2)))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value,
        2
    );

    // Act
    drop(tx);

    // Assert
    assert_stream_ended(&mut result, 500).await;

    // Act
    let logs = error_log.lock();

    // Assert
    assert_eq!(logs.len(), 2);
    assert!(logs[0].contains("error1"));
    assert!(logs[1].contains("error2"));

    Ok(())
}

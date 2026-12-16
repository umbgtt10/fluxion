// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::stream_item::StreamItem;
use fluxion_test_utils::helpers::{test_channel, test_channel_with_errors, unwrap_value};
use fluxion_test_utils::test_stream_ext::TestStreamExt;

#[tokio::test]
#[should_panic = "Expected stream to end but it returned a value"]
async fn test_assert_ended_returns_value() {
    // Arrange
    let (tx, mut stream) = test_channel::<i32>();

    // Act
    tx.unbounded_send(42).unwrap();

    // Assert
    stream.assert_ended(500).await;
}

#[tokio::test]
async fn test_assert_ended_success() {
    // Arrange
    let (tx, mut stream) = test_channel::<i32>();

    // Act
    drop(tx);

    // Assert
    stream.assert_ended(500).await;
}

#[tokio::test]
#[should_panic = "Timeout: Stream did not end within 100 ms"]
async fn test_assert_ended_timeout() {
    // Arrange
    let (_tx, mut stream) = test_channel::<i32>();

    // Act & Assert
    stream.assert_ended(100).await;
}

#[tokio::test]
async fn test_assert_no_element_emitted() {
    // Arrange
    let (_tx, mut stream) = test_channel::<i32>();

    // Act & Assert
    stream.assert_no_element_emitted(100).await;
}

#[tokio::test]
async fn test_unwrap_all_stream_ended_returns_values_without_errors() {
    // Arrange
    let (tx, mut stream) = test_channel_with_errors::<i32>();

    // Act
    tx.unbounded_send(StreamItem::Value(1)).unwrap();
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("skipped")))
        .unwrap();
    tx.unbounded_send(StreamItem::Value(2)).unwrap();
    drop(tx);

    // Assert
    assert_eq!(stream.unwrap_all(500).await, vec![1, 2]);
}

#[tokio::test]
async fn test_unwrap_all_stream_open_returns_values_at_timeout() {
    // Arrange
    let (tx, mut stream) = test_channel::<i32>();

    // Act
    tx.unbounded_send(1).unwrap();

    // Assert
    assert_eq!(stream.unwrap_all(100).await, vec![1]);
}

#[tokio::test]
#[should_panic = "called `Option::unwrap()` on a `None` value"]
async fn test_unwrap_next_empty() {
    // Arrange
    let (tx, mut stream) = test_channel::<i32>();

    // Act
    drop(tx);

    // Assert
    stream.unwrap_next(500).await;
}

#[tokio::test]
#[should_panic = "Expected Value but got Error: Stream processing error: injected error"]
async fn test_unwrap_next_error_injected() {
    // Arrange
    let (tx, mut stream) = test_channel_with_errors::<i32>();

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "injected error",
    )))
    .unwrap();

    // Assert
    unwrap_value(Some(stream.unwrap_next(500).await));
}

#[tokio::test]
#[should_panic = "Timeout: No item received within 100 ms"]
async fn test_unwrap_next_timeout() {
    // Arrange
    let (_tx, mut stream) = test_channel::<i32>();

    // Act & Assert
    stream.unwrap_next(100).await;
}

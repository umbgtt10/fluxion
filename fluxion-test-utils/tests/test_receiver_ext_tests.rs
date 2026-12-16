// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use fluxion_test_utils::test_receiver_ext::TestReceiverExt;
use futures::channel::mpsc::unbounded;

#[tokio::test]
#[should_panic = "Unexpected item received within 100 ms"]
async fn test_assert_no_recv_item_sent_panics() {
    // Arrange
    let (tx, mut rx) = unbounded::<i32>();

    // Act
    tx.unbounded_send(7).unwrap();

    // Assert
    rx.assert_no_recv(100).await;
}

#[tokio::test]
async fn test_assert_no_recv_nothing_sent_returns() {
    // Arrange
    let (_tx, mut rx) = unbounded::<i32>();

    // Act & Assert
    rx.assert_no_recv(100).await;
}

#[tokio::test]
async fn test_recv_timeout_item_sent_returns_it() {
    // Arrange
    let (tx, mut rx) = unbounded::<i32>();

    // Act
    tx.unbounded_send(7).unwrap();

    // Assert
    assert_eq!(rx.recv_timeout(500).await, Some(7));
}

#[tokio::test]
#[should_panic = "Timeout: No item received within 100 ms"]
async fn test_recv_timeout_nothing_sent_panics() {
    // Arrange
    let (_tx, mut rx) = unbounded::<i32>();

    // Act & Assert
    rx.recv_timeout(100).await;
}

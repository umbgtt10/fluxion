// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use fluxion_rx::ordered_merge::indexed_ordered_merge::IndexedOrderedMerge;
use futures::channel::mpsc::{unbounded, UnboundedReceiver};
use futures::StreamExt;

#[tokio::test]
async fn next_all_streams_ended_yields_none() {
    // Arrange
    let (first_tx, first_rx) = unbounded::<i32>();
    let (second_tx, second_rx) = unbounded::<i32>();
    drop(first_tx);
    drop(second_tx);
    let mut merged = IndexedOrderedMerge::new(vec![first_rx, second_rx]);

    // Act
    let item = merged.next().await;

    // Assert
    assert_eq!(item, None);
}

#[tokio::test]
async fn next_equal_items_yields_lower_index_first() {
    // Arrange
    let (first_tx, first_rx) = unbounded::<i32>();
    let (second_tx, second_rx) = unbounded::<i32>();
    second_tx.unbounded_send(5).unwrap();
    first_tx.unbounded_send(5).unwrap();
    drop(first_tx);
    drop(second_tx);
    let merged = IndexedOrderedMerge::new(vec![first_rx, second_rx]);

    // Act
    let items: Vec<(i32, usize)> = merged.collect().await;

    // Assert
    assert_eq!(items, vec![(5, 0), (5, 1)]);
}

#[tokio::test]
async fn next_interleaved_streams_yields_each_item_with_its_stream_index() {
    // Arrange
    let (first_tx, first_rx) = unbounded::<i32>();
    let (second_tx, second_rx) = unbounded::<i32>();
    for value in [1, 3] {
        first_tx.unbounded_send(value).unwrap();
    }
    for value in [2, 4] {
        second_tx.unbounded_send(value).unwrap();
    }
    drop(first_tx);
    drop(second_tx);
    let merged = IndexedOrderedMerge::new(vec![first_rx, second_rx]);

    // Act
    let items: Vec<(i32, usize)> = merged.collect().await;

    // Assert
    assert_eq!(items, vec![(1, 0), (2, 1), (3, 0), (4, 1)]);
}

#[tokio::test]
async fn next_one_stream_pending_yields_the_buffered_item() {
    // Arrange
    let (_first_tx, first_rx) = unbounded::<i32>();
    let (second_tx, second_rx) = unbounded::<i32>();
    second_tx.unbounded_send(2).unwrap();
    let streams: Vec<UnboundedReceiver<i32>> = vec![first_rx, second_rx];
    let mut merged = IndexedOrderedMerge::new(streams);

    // Act
    let item = merged.next().await;

    // Assert
    assert_eq!(item, Some((2, 1)));
}

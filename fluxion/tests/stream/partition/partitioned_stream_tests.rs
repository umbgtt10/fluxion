// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use fluxion_core::stream_item::StreamItem;
use fluxion_rx::runtime::fluxion_task::FluxionTask;
use fluxion_rx::stream::partition::partitioned_stream::PartitionedStream;
use fluxion_test_utils::sequenced::Sequenced;
use fluxion_test_utils::test_data::TestData;
use fluxion_test_utils::test_stream_ext::TestStreamExt;
use futures::stream::iter;
use std::sync::{Arc, Mutex};

#[tokio::test]
async fn drop_of_the_last_partition_cancels_the_task() {
    // Arrange
    let token = Arc::new(Mutex::new(None));
    let slot = token.clone();
    let task = FluxionTask::spawn(move |cancel| {
        *slot.lock().unwrap() = Some(cancel);
        async {}
    });
    let inner = iter(Vec::<StreamItem<Sequenced<TestData>>>::new());
    let stream = PartitionedStream::new(Box::pin(inner), Arc::new(task));

    // Act
    drop(stream);

    // Assert
    assert!(token.lock().unwrap().as_ref().unwrap().is_cancelled());
}

#[tokio::test]
async fn poll_next_forwards_the_inner_streams_item() {
    // Arrange
    let task = FluxionTask::spawn(|_cancel| async {});
    let inner = iter(vec![StreamItem::Value(Sequenced::new(
        TestData::person_alice(),
    ))]);
    let mut stream = PartitionedStream::new(Box::pin(inner), Arc::new(task));

    // Act
    let item = stream.unwrap_next(100).await;

    // Assert
    assert_eq!(item.unwrap().into_inner(), TestData::person_alice());
}

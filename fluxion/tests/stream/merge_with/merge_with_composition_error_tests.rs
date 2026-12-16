// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::stream::merge_with::merged_stream::MergedStream;
use fluxion_test_utils::{
    helpers::{test_channel_with_errors, unwrap_stream},
    person::Person,
    sequenced::Sequenced,
    test_data::{person_alice, person_bob, TestData},
};
use futures::StreamExt;

#[tokio::test]
async fn test_merge_with_multiple_streams_error() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel_with_errors::<Sequenced<TestData>>();
    let (tx2, stream2) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut result = MergedStream::seed::<Sequenced<Person>>(Person::new("State".to_string(), 0))
        .merge_with(stream1, |item: TestData, state: &mut Person| {
            if let TestData::Person(p) = item {
                state.age += p.age;
            }
            state.clone()
        })
        .merge_with(stream2, |item: TestData, state: &mut Person| {
            if let TestData::Person(p) = item {
                state.age += p.age;
            }
            state.clone()
        });

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::new(person_alice())))?;

    // Assert
    assert!(
        matches!(unwrap_stream(&mut result, 100).await, StreamItem::Value(ref v) if v.value.age == 25)
    );

    // Act
    tx2.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error2")))?;

    // Assert
    assert!(
        matches!(result.next().await.unwrap(), StreamItem::Error(ref e) if e.to_string() == "Stream processing error: Error2")
    );

    // Act
    tx1.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error1")))?;

    // Assert
    assert!(
        matches!(result.next().await.unwrap(), StreamItem::Error(ref e) if e.to_string() == "Stream processing error: Error1")
    );

    // Act
    tx2.unbounded_send(StreamItem::Value(Sequenced::new(person_bob())))?;

    // Assert
    assert!(
        matches!(unwrap_stream(&mut result, 100).await, StreamItem::Value(ref v) if v.value.age == 55)
    );

    Ok(())
}

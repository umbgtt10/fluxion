// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::stream::with_latest_from::with_latest_from_ext::WithLatestFromExt;
use fluxion_test_utils::{
    helpers::{test_channel_with_errors, unwrap_stream},
    person::Person,
    sequenced::Sequenced,
};

#[tokio::test]
async fn test_with_latest_from_error_propagation_at_end_of_chain() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel_with_errors::<Sequenced<Person>>();
    let (tx2, stream2) = test_channel_with_errors::<Sequenced<Person>>();

    let mut result = stream1
        .map_ordered(|x| {
            let ts = HasTimestamp::timestamp(&x);
            let mut p = x.into_inner();
            p.age *= 2;
            Sequenced::with_timestamp(p, ts)
        })
        .with_latest_from(stream2, |state| {
            let values = state.values();
            let age_sum = values[0].age + values[1].age;
            Sequenced::new(Person::new("Combined".to_string(), age_sum))
        });

    // Act
    tx2.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        Person::new("Secondary".to_string(), 10),
        0,
    )))?;
    tx2.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        Person::new("Secondary".to_string(), 999),
        1000,
    )))?;
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        Person::new("Main".to_string(), 5),
        1,
    )))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(ref v) if v.value.age == 20
    ));

    // Act
    tx1.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error1")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        Person::new("Main".to_string(), 6),
        2,
    )))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(ref v) if v.value.age == 22
    ));

    Ok(())
}

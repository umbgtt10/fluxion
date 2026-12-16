// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::stream::take_while_with::take_while_ext::TakeWhileExt;
use fluxion_test_utils::{
    helpers::{test_channel_with_errors, unwrap_stream},
    person::Person,
    sequenced::Sequenced,
};

#[tokio::test]
async fn test_take_while_with_error_propagation_at_end_of_chain() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<Person>>();
    let (condition_tx, condition_stream) = test_channel_with_errors::<Sequenced<bool>>();

    let mut result = source_stream
        .map_ordered(|seq| {
            let ts = HasTimestamp::timestamp(&seq);
            let mut p = seq.into_inner();
            p.age += 1;
            Sequenced::with_timestamp(p, ts)
        })
        .take_while_with(condition_stream, |cond| *cond);

    // Act
    condition_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(true, 0)))?;
    condition_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(false, 3)))?;
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        Person::new("Alice".to_string(), 10),
        1,
    )))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(ref v) if v.value.age == 11
    ));

    // Act
    source_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error1")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        Person::new("Bob".to_string(), 20),
        2,
    )))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(ref v) if v.value.age == 21
    ));

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        Person::new("Charlie".to_string(), 30),
        3,
    )))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(ref v) if v.value.age == 31
    ));

    Ok(())
}

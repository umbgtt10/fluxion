// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::fluxion_subject::FluxionSubject;
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::stream::ordered_merge::ordered_stream_ext::OrderedStreamExt;
use fluxion_rx::stream::skip_items::skip_items_ext::SkipItemsExt;
use fluxion_rx::stream::start_with::start_with_ext::StartWithExt;
use fluxion_rx::stream::with_latest_from::with_latest_from_ext::WithLatestFromExt;
use fluxion_test_utils::helpers::{
    assert_no_element_emitted, assert_stream_ended, test_channel, test_channel_with_errors,
    unwrap_stream, unwrap_value,
};
use fluxion_test_utils::sequenced::Sequenced;
use fluxion_test_utils::test_data::{
    animal_dog, person_alice, person_bob, person_charlie, person_dave, person_diane, TestData,
};

fn animal_legs(data: &TestData) -> u32 {
    match data {
        TestData::Animal(animal) => animal.legs,
        other => panic!("expected animal, got {other:?}"),
    }
}

fn person_age(data: &TestData) -> u32 {
    match data {
        TestData::Person(person) => person.age,
        other => panic!("expected person, got {other:?}"),
    }
}

#[tokio::test]
async fn subject_skip_items_with_latest_from_ignores_prelude() -> Result<()> {
    // Arrange
    let primary: FluxionSubject<Sequenced<TestData>> = FluxionSubject::new();
    let context: FluxionSubject<Sequenced<TestData>> = FluxionSubject::new();

    let mut stream = primary
        .subscribe()
        .unwrap()
        .start_with(vec![
            StreamItem::Value(Sequenced::with_timestamp(person_alice(), 1)),
            StreamItem::Value(Sequenced::with_timestamp(person_bob(), 2)),
        ])
        .skip_items(2)
        .with_latest_from(context.subscribe().unwrap(), |state| {
            let values = state.values();
            let age = person_age(&values[0]);
            let legs = animal_legs(&values[1]);
            Sequenced::new(age * legs)
        });

    // Act
    context.send(StreamItem::Value(Sequenced::with_timestamp(
        animal_dog(),
        3,
    )))?;
    primary.send(StreamItem::Value(Sequenced::with_timestamp(
        person_charlie(),
        4,
    )))?;

    // Assert
    assert_eq!(
        unwrap_stream(&mut stream, 200).await.unwrap().into_inner(),
        140
    );
    Ok(())
}

#[tokio::test]
async fn test_map_ordered_skip_items() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();

    let mut result = stream
        .map_ordered(|item| Sequenced::new(item.into_inner()))
        .skip_items(2);

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;
    tx.unbounded_send(Sequenced::new(person_dave()))?;
    tx.unbounded_send(Sequenced::new(person_bob()))?;
    tx.unbounded_send(Sequenced::new(person_charlie()))?;
    tx.unbounded_send(Sequenced::new(person_diane()))?;

    // Assert
    assert_eq!(
        unwrap_stream(&mut result, 100).await.unwrap().into_inner(),
        person_bob()
    );
    assert_eq!(
        unwrap_stream(&mut result, 100).await.unwrap().into_inner(),
        person_charlie()
    );
    assert_eq!(
        unwrap_stream(&mut result, 100).await.unwrap().into_inner(),
        person_diane()
    );

    Ok(())
}

#[tokio::test]
async fn test_map_ordered_then_skip_items_propagates_error() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut result = stream.map_ordered(|x| x).skip_items(1);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_alice())))?;
    assert_no_element_emitted(&mut result, 100).await;

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Map error")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_bob())))?;
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(_)
    ));

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_then_skip_items() -> Result<()> {
    // Arrange
    let (s1_tx, s1_rx) = test_channel::<Sequenced<TestData>>();
    let (s2_tx, s2_rx) = test_channel::<Sequenced<TestData>>();

    let mut stream = s1_rx.ordered_merge(vec![s2_rx]).skip_items(3);

    // Act
    s1_tx.unbounded_send(Sequenced::new(person_alice()))?;
    s2_tx.unbounded_send(Sequenced::new(person_bob()))?;
    s1_tx.unbounded_send(Sequenced::new(person_charlie()))?;
    s2_tx.unbounded_send(Sequenced::new(person_dave()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut stream, 500).await)).value(),
        person_dave()
    );

    // Act
    s1_tx.unbounded_send(Sequenced::new(person_diane()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut stream, 500).await)).value(),
        person_diane()
    );

    Ok(())
}

#[tokio::test]
async fn test_skip_counts_errors_as_items() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.skip_items(3);

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error1")))?;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error2")))?;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error3")))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::new(1)))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(ref v) if *v.value() == 1
    ));

    Ok(())
}

#[tokio::test]
async fn test_skip_more_than_available() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<_>>();
    let mut result = stream.skip_items(10);

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;
    tx.unbounded_send(Sequenced::new(person_bob()))?;
    drop(tx);

    // Assert
    assert_stream_ended(&mut result, 100).await;

    Ok(())
}

#[tokio::test]
async fn test_skip_propagates_errors() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.skip_items(2);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(1)))?;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error")))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::new(2)))?;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error2")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(_)
    ));
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    Ok(())
}

#[tokio::test]
async fn test_skip_skips_initial_items() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<_>>();
    let mut result = stream.skip_items(2);

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;
    tx.unbounded_send(Sequenced::new(person_bob()))?;
    tx.unbounded_send(Sequenced::new(person_charlie()))?;
    drop(tx);

    // Assert
    assert_eq!(
        unwrap_stream(&mut result, 100).await.unwrap().into_inner(),
        person_charlie()
    );

    assert_stream_ended(&mut result, 100).await;

    Ok(())
}

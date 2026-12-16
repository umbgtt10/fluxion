// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_core::stream_item::StreamItem;
use fluxion_core::timestamped::Timestamped;
use fluxion_rx::stream::combine_latest::combine_latest_ext::CombineLatestExt;
use fluxion_rx::stream::combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt;
use fluxion_rx::stream::distinct_until_changed::distinct_until_changed_ext::DistinctUntilChangedExt;
use fluxion_rx::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::stream::ordered_merge::ordered_stream_ext::OrderedStreamExt;
use fluxion_rx::stream::take_latest_when::take_latest_when_ext::TakeLatestWhenExt;
use fluxion_rx::stream::types::CombinedState;
use fluxion_test_utils::{
    helpers::{assert_no_element_emitted, test_channel, unwrap_stream},
    sequenced::Sequenced,
    test_data::{animal_dog, person_alice, person_bob, person_charlie, person_dave, TestData},
};

static COMBINE_FILTER: fn(&CombinedState<TestData, u64>) -> bool = |_| true;
static FILTER: fn(&TestData) -> bool = |_| true;

#[tokio::test]
async fn test_combine_latest_combine_with_previous() -> Result<()> {
    // Arrange
    let (person_tx, person_rx) = test_channel::<Sequenced<TestData>>();
    let (animal_tx, animal_rx) = test_channel::<Sequenced<TestData>>();

    let person_stream = person_rx;
    let animal_stream = animal_rx;

    let mut composed = person_stream
        .combine_latest(vec![animal_stream], COMBINE_FILTER)
        .combine_with_previous();

    // Act
    person_tx.unbounded_send(Sequenced::new(person_alice()))?;
    animal_tx.unbounded_send(Sequenced::new(animal_dog()))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut composed, 500).await,
        StreamItem::Value(val) if val.previous.is_none() && {
            let state = val.current.clone().into_inner();
            let values = state.values();
            values[0] == person_alice() && values[1] == animal_dog()
        }
    ));

    // Act
    person_tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut composed, 500).await,
        StreamItem::Value(val) if {
            let prev_state = val.previous.clone().unwrap().into_inner();
            let prev_values = prev_state.values();
            prev_values[0] == person_alice() && prev_values[1] == animal_dog()
        } && {
            let curr_state = val.current.clone().into_inner();
            let curr_values = curr_state.values();
            curr_values[0] == person_bob() && curr_values[1] == animal_dog()
        }
    ));

    Ok(())
}

#[tokio::test]
async fn test_combine_latest_with_distinct_until_changed_composition() -> Result<()> {
    // Arrange
    let (stream1_tx, stream1) = test_channel::<Sequenced<TestData>>();
    let (stream2_tx, stream2) = test_channel::<Sequenced<TestData>>();

    let mut result = stream1
        .combine_latest(vec![stream2], |_| true)
        .map_ordered(|state| {
            let age1 = match &state.values()[0] {
                TestData::Person(p) => p.age,
                _ => 0,
            };
            let age2 = match &state.values()[1] {
                TestData::Person(p) => p.age,
                _ => 0,
            };
            let sum = age1 + age2;
            Sequenced::new(sum)
        })
        .distinct_until_changed()
        .combine_with_previous();

    // Act
    stream1_tx.unbounded_send(Sequenced::new(person_alice()))?;
    stream2_tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(val) if val.current.value == 55 && val.previous.is_none()
    ));

    // Act
    stream1_tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(val) if val.current.value == 60 && matches!(&val.previous, Some(prev) if prev.value == 55)
    ));

    // Act
    stream2_tx.unbounded_send(Sequenced::new(person_charlie()))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(val) if val.current.value == 65 && matches!(&val.previous, Some(prev) if prev.value == 60)
    ));

    // Act
    stream1_tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    stream2_tx.unbounded_send(Sequenced::new(person_dave()))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(val) if val.current.value == 58 && matches!(&val.previous, Some(prev) if prev.value == 65)
    ));

    // Act
    drop(stream1_tx);
    drop(stream2_tx);

    // Assert
    Ok(())
}

#[tokio::test]
async fn test_complex_composition_ordered_merge_and_combine_with_previous() -> Result<()> {
    // Arrange
    let (person1_tx, person1_rx) = test_channel::<Sequenced<TestData>>();
    let (person2_tx, person2_rx) = test_channel::<Sequenced<TestData>>();

    let person1_stream = person1_rx;
    let person2_stream = person2_rx;

    let mut stream = person1_stream
        .ordered_merge(vec![person2_stream])
        .combine_with_previous();

    // Act
    person1_tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut stream, 500).await,
        StreamItem::Value(val) if val.previous.is_none() && val.current.value == person_alice()
    ));

    // Act
    person2_tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut stream, 500).await,
        StreamItem::Value(val) if val.current.value == person_bob() && matches!(&val.previous, Some(prev) if prev.value == person_alice())
    ));

    // Act
    person1_tx.unbounded_send(Sequenced::new(person_charlie()))?; // 35

    // Assert
    assert!(matches!(
        unwrap_stream(&mut stream, 500).await,
        StreamItem::Value(val) if val.current.value == person_charlie() && matches!(&val.previous, Some(prev) if prev.value == person_bob())
    ));

    Ok(())
}

#[tokio::test]
async fn test_filter_ordered_combine_with_previous() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();

    let mut stream = stream
        .filter_ordered(|test_data| match test_data {
            TestData::Person(p) => p.age > 25,
            _ => false,
        })
        .combine_with_previous();

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    assert_no_element_emitted(&mut stream, 500).await;

    // Act
    tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut stream, 500).await,
        StreamItem::Value(val) if val.previous.is_none() && val.current.value == person_bob()
    ));

    // Act
    tx.unbounded_send(Sequenced::new(person_charlie()))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut stream, 500).await,
        StreamItem::Value(val) if val.current.value == person_charlie() && matches!(&val.previous, Some(prev) if prev.value == person_bob())
    ));

    // Act
    tx.unbounded_send(Sequenced::new(person_dave()))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut stream, 500).await,
        StreamItem::Value(val) if val.current.value == person_dave() && matches!(&val.previous, Some(prev) if prev.value == person_charlie())
    ));

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_combine_with_previous() -> Result<()> {
    // Arrange
    let (person_tx, person_rx) = test_channel::<Sequenced<TestData>>();
    let (animal_tx, animal_rx) = test_channel::<Sequenced<TestData>>();

    let person_stream = person_rx;
    let animal_stream = animal_rx;

    let mut composed = person_stream
        .ordered_merge(vec![animal_stream])
        .combine_with_previous();

    // Act
    person_tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut composed, 500).await,
        StreamItem::Value(val) if val.previous.is_none() && val.current.value == person_alice()
    ));

    // Act
    animal_tx.unbounded_send(Sequenced::new(animal_dog()))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut composed, 500).await,
        StreamItem::Value(val) if val.current.value == animal_dog() && matches!(&val.previous, Some(prev) if prev.value == person_alice())
    ));

    // Act
    person_tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut composed, 500).await,
        StreamItem::Value(val) if val.current.value == person_bob() && matches!(&val.previous, Some(prev) if prev.value == animal_dog())
    ));

    Ok(())
}

#[tokio::test]
async fn test_take_latest_when_combine_with_previous() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel::<Sequenced<TestData>>();

    let mut composed = source_stream
        .take_latest_when(filter_stream, FILTER)
        .combine_with_previous();

    // Act
    source_tx.unbounded_send(Sequenced::new(person_alice()))?;
    filter_tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut composed, 500).await,
        StreamItem::Value(val) if val.previous.is_none() && val.current.value == person_alice()
    ));

    // Act
    source_tx.unbounded_send(Sequenced::new(person_bob()))?;
    filter_tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut composed, 500).await,
        StreamItem::Value(val) if val.current.value == person_bob() && matches!(&val.previous, Some(prev) if prev.value == person_alice())
    ));

    // Act
    source_tx.unbounded_send(Sequenced::new(person_charlie()))?;
    filter_tx.unbounded_send(Sequenced::new(person_charlie()))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut composed, 500).await,
        StreamItem::Value(val) if val.current.value == person_charlie() && matches!(&val.previous, Some(prev) if prev.value == person_bob())
    ));

    // Act
    source_tx.unbounded_send(Sequenced::new(person_dave()))?;
    filter_tx.unbounded_send(Sequenced::new(person_dave()))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut composed, 500).await,
        StreamItem::Value(val) if val.current.value == person_dave() && matches!(&val.previous, Some(prev) if prev.value == person_charlie())
    ));

    Ok(())
}

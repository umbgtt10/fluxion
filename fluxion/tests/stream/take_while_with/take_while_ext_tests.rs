// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::fluxion_subject::FluxionSubject;
use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::stream_item::StreamItem;
use fluxion_core::timestamped::Timestamped;
use fluxion_rx::stream::combine_latest::combine_latest_ext::CombineLatestExt;
use fluxion_rx::stream::combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt;
use fluxion_rx::stream::combined_state::CombinedState;
use fluxion_rx::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::stream::ordered_merge::ordered_stream_ext::OrderedStreamExt;
use fluxion_rx::stream::take_latest_when::take_latest_when_ext::TakeLatestWhenExt;
use fluxion_rx::stream::take_while_with::take_while_ext::TakeWhileExt;
use fluxion_test_utils::helpers::{test_channel, test_channel_with_errors, unwrap_value};
use fluxion_test_utils::person::Person;
use fluxion_test_utils::sequenced::Sequenced;
use fluxion_test_utils::test_data::TestData;
use fluxion_test_utils::test_stream_ext::TestStreamExt;
use futures::{FutureExt, StreamExt};

static COMBINE_FILTER: fn(&CombinedState<TestData, u64>) -> bool = |_| true;
static LATEST_FILTER: fn(&TestData) -> bool = |_| true;

#[tokio::test]
async fn subject_take_while_with_stops_on_short_plants() -> Result<()> {
    // Arrange
    let (src_tx, src_rx) = test_channel::<Sequenced<TestData>>();
    let gate: FluxionSubject<Sequenced<TestData>> = FluxionSubject::new();

    let mut stream = src_rx.take_while_with(
        gate.subscribe().unwrap(),
        |plant| matches!(plant, TestData::Plant(ref p) if p.height >= 100),
    );

    // Act
    // Initialize gate before first source so emission is allowed
    gate.send(StreamItem::Value(Sequenced::new(
        TestData::plant_sunflower(),
    )))?;
    src_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert!(matches!(
        stream.unwrap_next(200).await.unwrap().into_inner(),
        TestData::Person(ref person) if person.name == "Alice"
    ));

    // Act
    // Drop gate below threshold, then send next source to trigger termination
    gate.send(StreamItem::Value(Sequenced::new(TestData::plant_rose())))?;
    src_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    // After predicate becomes false, stream stays silent; ensure no further output is emitted
    stream.assert_ended(200).await;
    Ok(())
}

#[tokio::test]
async fn take_while_with_error_after_predicate_fails_is_not_passed() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result =
        source_stream.take_while_with(filter_stream, |f| matches!(f, TestData::Person(_)));
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::animal_dog(),
        1,
    )))?;
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_alice(),
        2,
    )))?;
    let at_stop = result.next().now_or_never();

    // Act
    filter_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("late")))?;
    source_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("late")))?;

    // Assert
    assert_eq!(at_stop, Some(None));
    result.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn take_while_with_predicate_fails_stream_ends() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel::<Sequenced<TestData>>();
    let mut result =
        source_stream.take_while_with(filter_stream, |f| matches!(f, TestData::Person(_)));
    filter_tx.unbounded_send(Sequenced::with_timestamp(TestData::person_alice(), 1))?;
    source_tx.unbounded_send(Sequenced::with_timestamp(TestData::person_bob(), 2))?;
    let first = result.unwrap_next(500).await;

    // Act
    filter_tx.unbounded_send(Sequenced::with_timestamp(TestData::animal_dog(), 3))?;
    source_tx.unbounded_send(Sequenced::with_timestamp(TestData::person_charlie(), 4))?;

    // Assert
    assert_eq!(*unwrap_value(Some(first)).value(), TestData::person_bob());
    result.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_combine_latest_take_while_with() -> Result<()> {
    // Arrange
    let (person_tx, person_rx) = test_channel::<Sequenced<TestData>>();
    let (animal_tx, animal_rx) = test_channel::<Sequenced<TestData>>();
    let (plant_tx, plant_rx) = test_channel::<Sequenced<TestData>>();
    let (filter_tx, filter_rx) = test_channel::<Sequenced<bool>>();

    let mut composed = person_rx
        .combine_latest(vec![animal_rx, plant_rx], COMBINE_FILTER)
        .take_while_with(filter_rx, |f| *f);

    // Act
    filter_tx.unbounded_send(Sequenced::new(true))?;
    person_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    plant_tx.unbounded_send(Sequenced::new(TestData::plant_rose()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(composed.unwrap_next(500).await))
            .into_inner()
            .values(),
        [
            TestData::person_alice(),
            TestData::animal_dog(),
            TestData::plant_rose()
        ]
    );

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(composed.unwrap_next(500).await))
            .into_inner()
            .values(),
        [
            TestData::person_bob(),
            TestData::animal_dog(),
            TestData::plant_rose()
        ]
    );

    // Act
    filter_tx.unbounded_send(Sequenced::new(false))?;
    person_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    composed.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_combine_with_previous_map_ordered_take_while_with_age_difference() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let (predicate_tx, predicate_rx) = test_channel::<Sequenced<bool>>();

    let mut stream = stream
        .combine_with_previous()
        .map_ordered(|stream_item| {
            let item = stream_item;
            let current_age = match item.current().value() {
                TestData::Person(p) => p.age,
                _ => 0,
            };
            let previous_age = item.previous().and_then(|prev| match prev.value() {
                TestData::Person(p) => Some(p.age),
                _ => None,
            });

            Sequenced::new(match previous_age {
                Some(prev) => current_age as i32 - prev as i32,
                None => 0,
            })
        })
        .take_while_with(predicate_rx, |p| *p);

    // Act
    predicate_tx.unbounded_send(Sequenced::new(true))?;
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(stream.unwrap_next(500).await)).value(),
        0
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(stream.unwrap_next(500).await)).value(),
        5
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_dave()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(stream.unwrap_next(500).await)).value(),
        -2
    );

    // Act
    predicate_tx.unbounded_send(Sequenced::new(false))?;
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    stream.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_filter_ordered_map_ordered_combine_with_previous_take_while_with() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let (predicate_tx, predicate_rx) = test_channel::<Sequenced<bool>>();

    let mut stream = stream
        .filter_ordered(|data| match data {
            TestData::Person(p) => p.age >= 30,
            _ => false,
        })
        .combine_with_previous()
        .map_ordered(|stream_item| {
            let item = stream_item;
            let current = match item.current().value() {
                TestData::Person(p) => p.name.clone(),
                _ => unreachable!(),
            };
            let previous = item.previous().map(|prev| match prev.value() {
                TestData::Person(p) => p.name.clone(),
                _ => unreachable!(),
            });
            Sequenced::new(format!("Current: {}, Previous: {:?}", current, previous))
        })
        .take_while_with(predicate_rx, |p| *p);

    // Act
    predicate_tx.unbounded_send(Sequenced::new(true))?;
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(stream.unwrap_next(500).await)).value(),
        "Current: Bob, Previous: None"
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(stream.unwrap_next(500).await)).value(),
        "Current: Charlie, Previous: Some(\"Bob\")"
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_dave()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_diane()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(stream.unwrap_next(500).await)).value(),
        "Current: Diane, Previous: Some(\"Charlie\")"
    );

    // Act
    predicate_tx.unbounded_send(Sequenced::new(false))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    stream.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_filter_ordered_take_while_with() -> Result<()> {
    // Arrange
    let (source_tx, source_rx) = test_channel::<Sequenced<TestData>>();
    let (other_tx, other_rx) = test_channel::<Sequenced<TestData>>();
    let (predicate_tx, predicate_rx) = test_channel::<Sequenced<TestData>>();

    let mut stream = source_rx
        .ordered_merge(vec![other_rx])
        .filter_ordered(|test_data| matches!(test_data, TestData::Person(_)))
        .take_while_with(predicate_rx, |_| true);

    // Act
    predicate_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    source_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    source_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(stream.unwrap_next(500).await)).value(),
        TestData::person_bob()
    );

    // Act
    other_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(stream.unwrap_next(500).await)).value(),
        TestData::person_charlie()
    );

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_take_while_with() -> Result<()> {
    // Arrange
    let (person_tx, person_rx) = test_channel::<Sequenced<TestData>>();
    let (animal_tx, animal_rx) = test_channel::<Sequenced<TestData>>();
    let (filter_tx, filter_rx) = test_channel::<Sequenced<bool>>();

    let mut composed = person_rx
        .ordered_merge(vec![animal_rx])
        .take_while_with(filter_rx, |f| *f);

    // Act
    filter_tx.unbounded_send(Sequenced::new(true))?;
    person_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(composed.unwrap_next(500).await)).value(),
        TestData::person_alice()
    );

    // Act
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(composed.unwrap_next(500).await)).value(),
        TestData::animal_dog()
    );

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(composed.unwrap_next(500).await)).value(),
        TestData::person_bob()
    );

    // Act
    filter_tx.unbounded_send(Sequenced::new(false))?;
    person_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    composed.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_take_latest_when_take_while_with() -> Result<()> {
    // Arrange
    let (source_tx, source_rx) = test_channel::<Sequenced<TestData>>();
    let (latest_filter_tx, latest_filter_rx) = test_channel::<Sequenced<TestData>>();
    let (while_filter_tx, while_filter_rx) = test_channel::<Sequenced<bool>>();

    let mut composed = source_rx
        .take_latest_when(latest_filter_rx, LATEST_FILTER)
        .take_while_with(while_filter_rx, |f| *f);

    // Act
    while_filter_tx.unbounded_send(Sequenced::new(true))?;
    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    latest_filter_tx
        .unbounded_send(Sequenced::new(TestData::person_alice()))
        .unwrap();

    // Assert
    assert_eq!(
        *unwrap_value(Some(composed.unwrap_next(500).await)).value(),
        TestData::person_alice()
    );

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    latest_filter_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(composed.unwrap_next(500).await)).value(),
        TestData::person_bob()
    );

    // Act
    while_filter_tx.unbounded_send(Sequenced::new(false))?;
    source_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;
    latest_filter_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    composed.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_take_while_always_true() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel::<Sequenced<TestData>>();

    let mut result =
        source_stream.take_while_with(filter_stream, |f| matches!(f, TestData::Person(_)));

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::animal_cat()
    );

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::animal_dog()
    );

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::person_alice()
    );

    Ok(())
}

#[tokio::test]
async fn test_take_while_basic() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel::<Sequenced<TestData>>();

    let mut result =
        source_stream.take_while_with(filter_stream, |f| matches!(f, TestData::Person(_)));

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::animal_cat()
    );

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::animal_dog()
    );

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::person_alice()
    );

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    source_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    result.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_take_while_complex_predicate() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel::<Sequenced<TestData>>();

    let mut result = source_stream.take_while_with(filter_stream, |f| match f {
        TestData::Person(p) => p.name == "Alice",
        _ => false,
    });

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::animal_cat()
    );

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::animal_dog()
    );

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    source_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    result.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_take_while_empty_source() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel::<Sequenced<TestData>>();

    let mut result =
        source_stream.take_while_with(filter_stream, |f| matches!(f, TestData::Person(_)));

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    drop(source_tx);
    drop(filter_tx);

    // Assert
    result.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_take_while_filer_unset() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel::<Sequenced<TestData>>();
    let (_, filter_stream) = test_channel::<Sequenced<TestData>>();

    let mut result =
        source_stream.take_while_with(filter_stream, |f| matches!(f, TestData::Person(_)));

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;
    source_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    Ok(())
}

#[tokio::test]
async fn test_take_while_filter_changes_back_to_true() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel::<Sequenced<TestData>>();

    let mut result =
        source_stream.take_while_with(filter_stream, |f| matches!(f, TestData::Person(_)));

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::animal_cat()
    );

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    source_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    result.assert_ended(500).await;

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    result.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_take_while_filter_updates_without_source() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel::<Sequenced<TestData>>();

    let mut result =
        source_stream.take_while_with(filter_stream, |f| matches!(f, TestData::Person(_)));

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    filter_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    filter_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::animal_cat()
    );

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::animal_dog()
    );
    Ok(())
}

#[tokio::test]
async fn test_take_while_interleaved_updates() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel::<Sequenced<TestData>>();

    let mut result =
        source_stream.take_while_with(filter_stream, |f| matches!(f, TestData::Person(_)));

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::animal_cat()
    );

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    source_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::animal_dog()
    );

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;
    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::person_alice()
    );

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    source_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    source_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    result.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_take_while_multiple_source_items_same_filter() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel::<Sequenced<TestData>>();

    let mut result =
        source_stream.take_while_with(filter_stream, |f| matches!(f, TestData::Person(_)));

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    source_tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::animal_cat()
    );

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::animal_dog()
    );

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::person_alice()
    );

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::person_bob()
    );

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    source_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    result.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_take_while_with_already_terminated() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel::<Sequenced<TestData>>();

    let mut result =
        source_stream.take_while_with(filter_stream, |f| matches!(f, TestData::Person(_)));

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert!(matches!(
        unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::Person(_)
    ));

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    result.assert_ended(500).await;

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    filter_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    result.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_take_while_with_alternating_filter_values() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel::<Sequenced<TestData>>();

    let mut result =
        source_stream.take_while_with(filter_stream, |f| matches!(f, TestData::Person(_)));

    // Act
    filter_tx.unbounded_send(Sequenced::with_timestamp(TestData::person_alice(), 1))?;
    source_tx.unbounded_send(Sequenced::with_timestamp(TestData::person_alice(), 2))?;

    // Assert
    assert!(matches!(
        unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::Person(_)
    ));

    // Act
    filter_tx.unbounded_send(Sequenced::with_timestamp(TestData::person_alice(), 3))?;
    source_tx.unbounded_send(Sequenced::with_timestamp(TestData::person_alice(), 4))?;

    // Assert
    assert!(matches!(
        unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::Person(_)
    ));

    // Act
    filter_tx.unbounded_send(Sequenced::with_timestamp(TestData::person_alice(), 5))?;
    source_tx.unbounded_send(Sequenced::with_timestamp(TestData::person_alice(), 6))?;

    // Assert
    assert!(matches!(
        unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::Person(_)
    ));

    Ok(())
}

#[tokio::test]
async fn test_take_while_with_error_at_start() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut result =
        source_stream.take_while_with(filter_stream, |f| matches!(f, TestData::Person(_)));

    // Act
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_alice(),
        1,
    )))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    source_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Early error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_alice(),
        2,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    Ok(())
}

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
        Person {
            name: "Alice".to_string(),
            age: 10,
        },
        1,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(ref v) if v.value().age == 11
    ));

    // Act
    source_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error1")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        Person {
            name: "Bob".to_string(),
            age: 20,
        },
        2,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(ref v) if v.value().age == 21
    ));

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        Person {
            name: "Charlie".to_string(),
            age: 30,
        },
        3,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(ref v) if v.value().age == 31
    ));

    Ok(())
}

#[tokio::test]
async fn test_take_while_with_error_recovery() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut result =
        source_stream.take_while_with(filter_stream, |f| matches!(f, TestData::Person(_)));

    // Act
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_alice(),
        1,
    )))?;
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_alice(),
        2,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    // Act
    source_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("err1")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    // aCT
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_alice(),
        3,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    // Act
    filter_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("err2")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_alice(),
        4,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    Ok(())
}

#[tokio::test]
async fn test_take_while_with_filter_error_at_start() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut result =
        source_stream.take_while_with(filter_stream, |f| matches!(f, TestData::Person(_)));

    // Act
    filter_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "Early filter error",
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_alice(),
        1,
    )))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_alice(),
        2,
    )))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_alice(),
        3,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    Ok(())
}

#[tokio::test]
async fn test_take_while_with_filter_false_on_first_source() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel::<Sequenced<TestData>>();

    let mut result =
        source_stream.take_while_with(filter_stream, |f| matches!(f, TestData::Person(_)));

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    result.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_take_while_with_filter_updates_then_source() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel::<Sequenced<TestData>>();

    let mut result =
        source_stream.take_while_with(filter_stream, |f| matches!(f, TestData::Person(_)));

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    filter_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert!(matches!(
        unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::Person(_)
    ));

    Ok(())
}

#[tokio::test]
async fn test_take_while_with_predicate_after_error() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut result =
        source_stream.take_while_with(filter_stream, |f| matches!(f, TestData::Person(_)));

    // Act
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    // Act
    source_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    Ok(())
}

#[tokio::test]
async fn test_take_while_with_propagates_filter_error() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut result =
        source_stream.take_while_with(filter_stream, |f| matches!(f, TestData::Person(_)));

    // Act
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    // Act
    filter_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "Filter error",
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    Ok(())
}

#[tokio::test]
async fn test_take_while_with_propagates_source_error() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut result =
        source_stream.take_while_with(filter_stream, |f| matches!(f, TestData::Person(_)));

    // Act
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    // Act
    source_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "Source error",
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    result.assert_no_element_emitted(500).await;

    Ok(())
}

#[tokio::test]
async fn test_take_while_with_source_before_filter() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel::<Sequenced<TestData>>();

    let mut result =
        source_stream.take_while_with(filter_stream, |f| matches!(f, TestData::Person(_)));

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert!(matches!(
        unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::Person(_)
    ));

    Ok(())
}

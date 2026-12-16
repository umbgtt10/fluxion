// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::fluxion_subject::FluxionSubject;
use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::stream::combine_latest::combine_latest_ext::CombineLatestExt;
use fluxion_rx::stream::combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt;
use fluxion_rx::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::stream::on_error::on_error_ext::OnErrorExt;
use fluxion_rx::stream::ordered_merge::ordered_stream_ext::OrderedStreamExt;
use fluxion_rx::stream::take_latest_when::take_latest_when_ext::TakeLatestWhenExt;
use fluxion_test_utils::helpers::{test_channel, test_channel_with_errors, unwrap_stream};
use fluxion_test_utils::person::Person;
use fluxion_test_utils::sequenced::Sequenced;
use fluxion_test_utils::test_data::{
    animal_dog, animal_spider, person_alice, person_bob, person_charlie, plant_rose, TestData,
};

#[tokio::test]
async fn subject_at_end_forwarding_chain_propagates_error() -> Result<()> {
    // Arrange
    let (tx, rx) = test_channel_with_errors::<Sequenced<TestData>>();
    let subject: FluxionSubject<Sequenced<TestData>> = FluxionSubject::new();

    let mut combined = rx.combine_latest(vec![subject.subscribe().unwrap()], |_| true);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(plant_rose())))?;
    subject.send(StreamItem::Value(Sequenced::new(person_alice())))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut combined, 200).await,
        StreamItem::Value(ref combined_state) if {
            let values = combined_state.values();
            values.len() == 2 &&
                matches!(values[0], TestData::Plant(ref p) if p.species == "Rose") &&
                matches!(values[1], TestData::Person(ref p) if p.name == "Alice")
        }
    ));

    // Act
    subject.send(StreamItem::Error(FluxionError::stream_error("sink fail")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut combined, 200).await,
        StreamItem::Error(FluxionError::StreamProcessingError { context }) if context == "sink fail"
    ));

    Ok(())
}

#[tokio::test]
async fn subject_at_start_complex_chain_propagates_error() -> Result<()> {
    // Arrange
    let subject: FluxionSubject<Sequenced<TestData>> = FluxionSubject::new();

    let mut stream = subject
        .subscribe()
        .unwrap()
        .map_ordered(|item| {
            let ts = item.timestamp();
            let mapped = match item.into_inner() {
                TestData::Person(person) => {
                    TestData::Person(Person::new(person.name, person.age + 1))
                }
                other => other,
            };
            Sequenced::with_timestamp(mapped, ts)
        })
        .filter_ordered(|data| matches!(data, TestData::Person(_)))
        .combine_with_previous()
        .map_ordered(|with_prev| {
            let ts = with_prev.current.timestamp();
            let current_age = match with_prev.current.into_inner() {
                TestData::Person(p) => p.age,
                _ => unreachable!(),
            };
            let prev_age = with_prev
                .previous
                .map(|p| match p.into_inner() {
                    TestData::Person(pp) => pp.age,
                    _ => 0,
                })
                .unwrap_or(0);
            Sequenced::with_timestamp(current_age + prev_age, ts)
        });

    // Act
    subject.send(StreamItem::Value(Sequenced::new(person_charlie())))?;

    // Assert
    assert_eq!(
        unwrap_stream(&mut stream, 200).await.unwrap().into_inner(),
        36
    );

    // Act
    subject.send(StreamItem::Value(Sequenced::new(person_alice())))?;

    // Assert
    assert_eq!(
        unwrap_stream(&mut stream, 200).await.unwrap().into_inner(),
        62
    );

    // Act
    subject.send(StreamItem::Error(FluxionError::stream_error("chain fail")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut stream, 200).await,
        StreamItem::Error(FluxionError::StreamProcessingError { context } ) if context == "chain fail"
    ));
    Ok(())
}

#[tokio::test]
async fn subject_in_middle_gate_error_terminates_stream() -> Result<()> {
    // Arrange
    // source -> take_latest_when(gate subject) -> assertions
    let (tx, rx) = test_channel::<Sequenced<TestData>>();
    let gate: FluxionSubject<Sequenced<TestData>> = FluxionSubject::new();

    let mut stream = rx.take_latest_when(
        gate.subscribe().unwrap(),
        |data| matches!(data, TestData::Animal(animal) if animal.legs >= 4),
    );

    // Act
    tx.unbounded_send(Sequenced::new(animal_dog()))?;
    gate.send(StreamItem::Value(Sequenced::new(animal_spider())))?; // initializes gate
    assert!(matches!(
        unwrap_stream(&mut stream, 200).await.unwrap().into_inner(),
        TestData::Animal(ref a) if a.species == "Dog"
    ));

    gate.send(StreamItem::Error(FluxionError::stream_error("gate boom")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut stream, 200).await,
        StreamItem::Error(FluxionError::StreamProcessingError { context }) if context == "gate boom"
    ));
    Ok(())
}

#[tokio::test]
async fn subject_on_error_with_ordered_merge_skips_transient() -> Result<()> {
    // Arrange
    let (tx, err_stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let gate: FluxionSubject<Sequenced<TestData>> = FluxionSubject::new();

    let mut merged = err_stream
        .on_error(|err| err.to_string().contains("transient"))
        .ordered_merge(vec![gate.subscribe().unwrap()]);

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "transient failure",
    )))?;
    gate.send(StreamItem::Value(Sequenced::with_timestamp(
        plant_rose(),
        1,
    )))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        person_bob(),
        2,
    )))?;

    let first = unwrap_stream(&mut merged, 200).await.unwrap().into_inner();

    // Assert
    assert!(matches!(first, TestData::Plant(ref p) if p.species == "Rose"));

    // Act
    let second = unwrap_stream(&mut merged, 200).await.unwrap().into_inner();

    // Assert
    assert!(matches!(second, TestData::Person(ref p) if p.name == "Bob"));
    Ok(())
}

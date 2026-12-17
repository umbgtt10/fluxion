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
use fluxion_rx::stream::combined_state::CombinedState;
use fluxion_rx::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::stream::ordered_merge::ordered_stream_ext::OrderedStreamExt;
use fluxion_rx::stream::take_latest_when::take_latest_when_ext::TakeLatestWhenExt;
use fluxion_rx::stream::with_latest_from::with_latest_from_ext::WithLatestFromExt;
use fluxion_test_utils::helpers::{test_channel, test_channel_with_errors, unwrap_value};
use fluxion_test_utils::person::Person;
use fluxion_test_utils::sequenced::Sequenced;
use fluxion_test_utils::test_data::TestData;
use fluxion_test_utils::test_stream_ext::TestStreamExt;
use fluxion_test_utils::test_wrapper::TestWrapper;
use futures::{FutureExt, StreamExt};

static FILTER: fn(&TestData) -> bool = |_| true;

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

fn result_selector(state: &CombinedState<TestData, u64>) -> CombinedState<TestData, u64> {
    state.clone()
}

#[tokio::test]
async fn subject_combines_with_latest_from() -> Result<()> {
    // Arrange
    let (primary_tx, primary_rx) = test_channel::<Sequenced<TestData>>();
    let secondary_subject: FluxionSubject<Sequenced<TestData>> = FluxionSubject::new();

    let primary = primary_rx;

    let mut stream = primary.with_latest_from(secondary_subject.subscribe().unwrap(), |state| {
        let values = state.values();
        let age = person_age(&values[0]);
        let legs = animal_legs(&values[1]);
        Sequenced::new(age * legs)
    });

    // Act
    secondary_subject.send(StreamItem::Value(Sequenced::new(TestData::animal_cat())))?;
    primary_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    assert_eq!(stream.unwrap_next(200).await.unwrap().into_inner(), 140);
    Ok(())
}

#[tokio::test]
async fn test_filter_ordered_with_latest_from() -> Result<()> {
    // Arrange
    let (primary_tx, primary_rx) = test_channel::<Sequenced<TestData>>();
    let (secondary_tx, secondary_rx) = test_channel::<Sequenced<TestData>>();

    let name_combiner = |state: &CombinedState<TestData, u64>| -> TestWrapper<String> {
        let person_name = match &state.values()[0] {
            TestData::Person(p) => p.name.clone(),
            _ => String::from("Unknown"),
        };
        let secondary_info = match &state.values()[1] {
            TestData::Animal(a) => format!("with animal {} ({} legs)", a.species, a.legs),
            TestData::Person(p) => format!("with person {} (age {})", p.name, p.age),
            TestData::Plant(p) => format!("with plant {} (height {})", p.species, p.height),
        };
        TestWrapper::new(
            format!("{} {}", person_name, secondary_info),
            state.timestamp(),
        )
    };

    let mut stream = primary_rx
        .filter_ordered(|test_data| matches!(test_data, TestData::Person(_)))
        .with_latest_from(secondary_rx, name_combiner);

    // Act
    secondary_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    primary_tx.unbounded_send(Sequenced::new(TestData::plant_rose()))?;
    primary_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    let result = unwrap_value(Some(stream.unwrap_next(500).await));
    let combined_name = result.clone().into_inner();

    // Assert
    assert_eq!(combined_name, "Alice with animal Dog (4 legs)");

    // Act
    secondary_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    primary_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    let result = unwrap_value(Some(stream.unwrap_next(500).await));
    let combined_name = result.clone().into_inner();

    // Assert
    assert_eq!(combined_name, "Charlie with person Bob (age 30)");

    // Act
    primary_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    primary_tx.unbounded_send(Sequenced::new(TestData::plant_rose()))?;

    // Assert
    stream.assert_no_element_emitted(100).await;

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_into_with_latest_from() -> Result<()> {
    // Arrange
    let (s1_tx, s1_rx) = test_channel::<Sequenced<TestData>>();
    let (s2_tx, s2_rx) = test_channel::<Sequenced<TestData>>();
    let (s3_tx, s3_rx) = test_channel::<Sequenced<TestData>>();

    let mut stream = s1_rx.ordered_merge(vec![s2_rx]).with_latest_from(
        s3_rx,
        |state: &CombinedState<TestData, u64>| -> Sequenced<String> {
            let values = state.values();
            let primary_name = match &values[0] {
                TestData::Person(p) => p.name.clone(),
                TestData::Animal(a) => a.species.clone(),
                _ => "Unknown".to_string(),
            };
            let secondary_name = match &values[1] {
                TestData::Person(p) => p.name.clone(),
                _ => "Unknown".to_string(),
            };
            Sequenced::new(format!("{} with {}", primary_name, secondary_name))
        },
    );

    // Act
    s3_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    s1_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(stream.unwrap_next(500).await)).value(),
        "Bob with Alice"
    );

    // Act
    s2_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(stream.unwrap_next(500).await)).value(),
        "Dog with Alice"
    );

    // Act
    s3_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;
    s1_tx.unbounded_send(Sequenced::new(TestData::person_dave()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(stream.unwrap_next(500).await)).value(),
        "Dave with Charlie"
    );

    Ok(())
}

#[tokio::test]
async fn test_take_latest_when_with_latest_from_custom_selector() -> Result<()> {
    // Arrange
    let (source_tx, source_rx) = test_channel::<Sequenced<TestData>>();
    let (trigger_tx, trigger_rx) = test_channel::<Sequenced<TestData>>();
    let (secondary_tx, secondary_rx) = test_channel::<Sequenced<TestData>>();

    let age_difference_selector = |state: &CombinedState<TestData, u64>| -> TestWrapper<String> {
        let primary_age = match &state.values()[0] {
            TestData::Person(p) => p.age as i32,
            _ => 0,
        };
        let secondary_age = match &state.values()[1] {
            TestData::Person(p) => p.age as i32,
            _ => 0,
        };
        let diff = primary_age - secondary_age;
        TestWrapper::new(format!("Age difference: {}", diff), state.timestamp())
    };

    let mut stream = source_rx
        .take_latest_when(trigger_rx, FILTER)
        .with_latest_from(secondary_rx, age_difference_selector);

    // Act
    secondary_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    source_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    trigger_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    let result = unwrap_value(Some(stream.unwrap_next(500).await));
    assert_eq!(result.clone().into_inner(), "Age difference: 5");

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;
    trigger_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(stream.unwrap_next(500).await)).into_inner(),
        "Age difference: 10"
    );

    // Act
    secondary_tx.unbounded_send(Sequenced::new(TestData::person_diane()))?;
    source_tx.unbounded_send(Sequenced::new(TestData::person_dave()))?;
    trigger_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(stream.unwrap_next(500).await)).into_inner(),
        "Age difference: -12"
    );

    Ok(())
}

#[tokio::test]
async fn test_with_latest_from_basic() -> Result<()> {
    // Arrange
    let (animal_tx, animal_stream) = test_channel();
    let (person_tx, person_stream) = test_channel();

    let mut result = animal_stream.with_latest_from(person_stream, result_selector);

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(result.unwrap_next(500).await))
            .into_inner()
            .values(),
        &[TestData::animal_cat(), TestData::person_alice()]
    );

    // Act
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(result.unwrap_next(500).await))
            .into_inner()
            .values(),
        &[TestData::animal_dog(), TestData::person_alice()]
    );

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert!(result.next().now_or_never().is_none());

    Ok(())
}

#[tokio::test]
async fn test_with_latest_from_both_streams_close_before_emission() -> Result<()> {
    // Arrange
    let (animal_tx, animal_stream) = test_channel::<Sequenced<TestData>>();
    let (person_tx, person_stream) = test_channel::<Sequenced<TestData>>();

    let mut result = animal_stream.with_latest_from(person_stream, result_selector);

    // Act
    drop(animal_tx);
    drop(person_tx);

    // Assert
    result.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_with_latest_from_composition_end_of_chain() -> Result<()> {
    // Arrange
    let (primary_tx, primary_rx) = test_channel::<Sequenced<TestData>>();
    let (secondary_tx, secondary_rx) = test_channel::<Sequenced<TestData>>();

    let age_combiner = |state: &CombinedState<TestData, u64>| -> Sequenced<String> {
        let primary_age = match &state.values()[0] {
            TestData::Person(p) => p.age,
            _ => 0,
        };
        let secondary_age = match &state.values()[1] {
            TestData::Person(p) => p.age,
            _ => 0,
        };
        Sequenced::new(format!("Combined age: {}", primary_age + secondary_age))
    };

    let mut stream = primary_rx
        .filter_ordered(|test_data| matches!(test_data, TestData::Person(_)))
        .with_latest_from(secondary_rx, age_combiner);

    // Act
    secondary_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    primary_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    primary_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(stream.unwrap_next(500).await)).value(),
        "Combined age: 55"
    );

    // Act
    primary_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(stream.unwrap_next(500).await)).value(),
        "Combined age: 60"
    );

    // Act
    secondary_tx.unbounded_send(Sequenced::new(TestData::person_diane()))?;
    primary_tx.unbounded_send(Sequenced::new(TestData::person_dave()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(stream.unwrap_next(500).await)).value(),
        "Combined age: 68"
    );

    Ok(())
}

#[tokio::test]
async fn test_with_latest_from_custom_selector() -> Result<()> {
    // Arrange
    let (animal_tx, animal_stream) = test_channel();
    let (person_tx, person_stream) = test_channel();

    let custom_selector = |state: &CombinedState<TestData, u64>| {
        let description = format!("{:?}", state.values()[0]);
        TestWrapper::new(description, state.timestamp())
    };

    let mut result = animal_stream.with_latest_from(person_stream, custom_selector);

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;

    // Assert
    assert!(
        unwrap_value(Some(result.unwrap_next(500).await))
            .value()
            .contains("Cat")
    );

    Ok(())
}

#[tokio::test]
async fn test_with_latest_from_error_before_secondary_ready() -> Result<()> {
    // Arrange
    let (primary_tx, primary_stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let (_, secondary_stream) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut result = primary_stream
        .with_latest_from(secondary_stream, |state: &CombinedState<TestData, u64>| {
            TestWrapper::new(true, state.timestamp())
        });

    // Act
    primary_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Early error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    Ok(())
}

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
            Sequenced::new(Person {
                name: "Combined".to_string(),
                age: age_sum,
            })
        });

    // Act
    tx2.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        Person {
            name: "Secondary".to_string(),
            age: 10,
        },
        0,
    )))?;
    tx2.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        Person {
            name: "Secondary".to_string(),
            age: 999,
        },
        1000,
    )))?;
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        Person {
            name: "Main".to_string(),
            age: 5,
        },
        1,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(ref v) if v.value().age == 20
    ));

    // Act
    tx1.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error1")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        Person {
            name: "Main".to_string(),
            age: 6,
        },
        2,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(ref v) if v.value().age == 22
    ));

    Ok(())
}

#[tokio::test]
async fn test_with_latest_from_large_number_of_emissions() -> Result<()> {
    // Arrange
    let (animal_tx, animal_stream) = test_channel();
    let (person_tx, person_stream) = test_channel();

    let mut result = animal_stream.with_latest_from(person_stream, result_selector);

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    for i in 0..100 {
        animal_tx.unbounded_send(Sequenced::new(TestData::animal(format!("Animal{}", i), 4)))?;
    }

    // Assert
    for i in 0..100 {
        let element = unwrap_value(Some(result.unwrap_next(500).await));
        assert_eq!(
            element.clone().into_inner().values()[1],
            TestData::person_alice()
        );
        if let TestData::Animal(ref animal) = element.clone().into_inner().values()[0] {
            assert_eq!(animal.species, format!("Animal{}", i));
        } else {
            panic!("Expected Animal");
        }
    }

    Ok(())
}

#[tokio::test]
async fn test_with_latest_from_multiple_concurrent_streams() -> Result<()> {
    // Arrange
    let (animal_tx1, animal_stream1) = test_channel();
    let (person_tx1, person_stream1) = test_channel();
    let (animal_tx2, animal_stream2) = test_channel();
    let (person_tx2, person_stream2) = test_channel();

    let stream1 = animal_stream1.with_latest_from(person_stream1, result_selector);
    let stream2 = animal_stream2.with_latest_from(person_stream2, result_selector);

    let mut stream1 = stream1;
    let mut stream2 = stream2;

    // Act
    person_tx1.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    animal_tx1.unbounded_send(Sequenced::new(TestData::animal_cat()))?;
    person_tx2.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    animal_tx2.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(stream1.unwrap_next(500).await))
            .into_inner()
            .values(),
        &[TestData::animal_cat(), TestData::person_alice()]
    );

    assert_eq!(
        unwrap_value(Some(stream2.unwrap_next(500).await))
            .into_inner()
            .values(),
        &[TestData::animal_dog(), TestData::person_bob()]
    );

    Ok(())
}

#[tokio::test]
async fn test_with_latest_from_ordering_preserved() -> Result<()> {
    // Arrange
    let (primary_tx, primary_stream) = test_channel();
    let (secondary_tx, secondary_stream) = test_channel();

    let mut result = primary_stream.with_latest_from(secondary_stream, result_selector);

    // Act
    secondary_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    primary_tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;
    primary_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    secondary_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    let element1 = unwrap_value(Some(result.unwrap_next(500).await));
    let ts1 = element1.timestamp();
    assert_eq!(
        element1.into_inner().values(),
        &[TestData::animal_cat(), TestData::person_alice()]
    );

    let element2 = unwrap_value(Some(result.unwrap_next(500).await));
    let ts2 = element2.timestamp();
    assert_eq!(
        element2.into_inner().values(),
        &[TestData::animal_dog(), TestData::person_alice()]
    );
    assert!(ts2 > ts1);
    result.assert_no_element_emitted(100).await;

    Ok(())
}

#[tokio::test]
async fn test_with_latest_from_primary_completes_early() -> Result<()> {
    // Arrange
    let (animal_tx, animal_stream) = test_channel();
    let (person_tx, person_stream) = test_channel();

    let mut result = animal_stream.with_latest_from(person_stream, result_selector);

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(result.unwrap_next(500).await))
            .into_inner()
            .values(),
        &[TestData::animal_cat(), TestData::person_alice()]
    );

    // Act
    drop(animal_tx);
    person_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    drop(person_tx);

    // Assert
    result.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_with_latest_from_primary_emits_first_no_output() -> Result<()> {
    // Arrange
    let (animal_tx, animal_stream) = test_channel();
    let (_person_tx, person_stream) = test_channel();

    let mut result = animal_stream.with_latest_from(person_stream, result_selector);

    // Act
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;

    // Assert
    assert!(result.next().now_or_never().is_none());

    Ok(())
}

#[tokio::test]
async fn test_with_latest_from_propagates_primary_error() -> Result<()> {
    // Arrange
    let (primary_tx, primary_stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let (secondary_tx, secondary_stream) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut result = primary_stream
        .with_latest_from(secondary_stream, |state: &CombinedState<TestData, u64>| {
            TestWrapper::new(true, state.timestamp())
        });

    // Act
    secondary_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_alice(),
        1,
    )))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    primary_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::animal_cat(),
        2,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(ref v) if v.value() == &true
    ));

    // Act
    primary_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "Primary error",
    )))?;

    // Assert
    assert!(
        matches!(result.unwrap_next(100).await, StreamItem::Error(_)),
        "Should propagate error from primary stream"
    );

    // Act
    primary_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::animal_dog(),
        4,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(ref v) if v.value() == &true
    ));

    Ok(())
}

#[tokio::test]
async fn test_with_latest_from_propagates_secondary_error() -> Result<()> {
    // Arrange
    let (primary_tx, primary_stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let (secondary_tx, secondary_stream) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut result = primary_stream
        .with_latest_from(secondary_stream, |state: &CombinedState<TestData, u64>| {
            TestWrapper::new(true, state.timestamp())
        });

    // Act
    secondary_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_alice(),
        1,
    )))?;
    result.assert_no_element_emitted(100).await;
    primary_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::animal_cat(),
        2,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(ref v) if v.value() == &true
    ));

    // Act
    secondary_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "Secondary error",
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    secondary_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_bob(),
        5,
    )))?;
    result.assert_no_element_emitted(100).await;
    primary_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::animal_dog(),
        6,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(ref v) if v.value() == &true
    ));

    Ok(())
}

#[tokio::test]
async fn test_with_latest_from_result_with_its_own_timestamp_type_is_emitted() -> Result<()> {
    // Arrange
    let (primary_tx, primary) = test_channel::<Sequenced<i32>>();
    let (other_tx, other) = test_channel::<Sequenced<i32>>();
    let mut result = primary.with_latest_from(other, |state: &CombinedState<i32, u64>| {
        CombinedState::new(vec![(state.values()[0] + state.values()[1], 7_u32)], 7_u32)
    });

    // Act
    other_tx.unbounded_send(Sequenced::with_timestamp(2, 1))?;
    primary_tx.unbounded_send(Sequenced::with_timestamp(3, 2))?;

    // Assert
    let emitted = unwrap_value(Some(result.unwrap_next(500).await));
    assert_eq!(emitted.values(), vec![5]);
    assert_eq!(emitted.timestamp(), 7_u32);

    Ok(())
}

#[tokio::test]
async fn test_with_latest_from_secondary_completes_early() -> Result<()> {
    // Arrange
    let (animal_tx, animal_stream) = test_channel();
    let (person_tx, person_stream) = test_channel();

    let mut result = animal_stream.with_latest_from(person_stream, result_selector);

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    drop(person_tx);
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(result.unwrap_next(500).await))
            .into_inner()
            .values(),
        &[TestData::animal_cat(), TestData::person_alice()]
    );

    // Act
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(result.unwrap_next(500).await))
            .into_inner()
            .values(),
        &[TestData::animal_dog(), TestData::person_alice()]
    );

    Ok(())
}

#[tokio::test]
async fn test_with_latest_from_secondary_emits_first_no_output() -> Result<()> {
    // Arrange
    let (_animal_tx, animal_stream) = test_channel();
    let (person_tx, person_stream) = test_channel();

    let mut result = animal_stream.with_latest_from(person_stream, result_selector);

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert!(result.next().now_or_never().is_none());

    Ok(())
}

#[tokio::test]
async fn test_with_latest_from_secondary_updates_latest() -> Result<()> {
    // Arrange
    let (animal_tx, animal_stream) = test_channel();
    let (person_tx, person_stream) = test_channel();

    let mut result = animal_stream.with_latest_from(person_stream, result_selector);

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(result.unwrap_next(500).await))
            .into_inner()
            .values(),
        &[TestData::animal_cat(), TestData::person_alice()]
    );

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    assert!(result.next().now_or_never().is_none());
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(result.unwrap_next(500).await))
            .into_inner()
            .values(),
        &[TestData::animal_dog(), TestData::person_bob()]
    );

    Ok(())
}

#[tokio::test]
async fn test_with_latest_from_selector_continues_after_error() -> Result<()> {
    // Arrange
    let (primary_tx, primary_stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let (secondary_tx, secondary_stream) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut result = primary_stream.with_latest_from(secondary_stream, |combined| combined.clone());

    // Act
    secondary_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_alice(),
        1,
    )))?;
    result.assert_no_element_emitted(100).await;
    primary_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::animal_cat(),
        2,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(ref v) if v.values().len() == 2
    ));

    // Act
    primary_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    secondary_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_bob(),
        4,
    )))?;
    result.assert_no_element_emitted(100).await;
    primary_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::animal_dog(),
        5,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(ref v) if v.values().len() == 2
    ));

    drop(primary_tx);
    drop(secondary_tx);

    Ok(())
}

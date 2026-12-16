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
use fluxion_rx::stream::distinct_until_changed::distinct_until_changed_ext::DistinctUntilChangedExt;
use fluxion_rx::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::stream::ordered_merge::ordered_stream_ext::OrderedStreamExt;
use fluxion_rx::stream::take_latest_when::take_latest_when_ext::TakeLatestWhenExt;
use fluxion_test_utils::helpers::{test_channel, test_channel_with_errors};
use fluxion_test_utils::person::Person;
use fluxion_test_utils::sequenced::Sequenced;
use fluxion_test_utils::test_data::TestData;
use fluxion_test_utils::test_stream_ext::TestStreamExt;
use tokio::spawn;

static COMBINE_FILTER: fn(&CombinedState<TestData, u64>) -> bool = |_| true;
static FILTER: fn(&TestData) -> bool = |_| true;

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
                TestData::Person(person) => TestData::Person(Person {
                    name: person.name,
                    age: person.age + 1,
                }),
                other => other,
            };
            Sequenced::with_timestamp(mapped, ts)
        })
        .filter_ordered(|data| matches!(data, TestData::Person(_)))
        .combine_with_previous()
        .map_ordered(|with_prev| {
            let ts = with_prev.current().timestamp();
            let current_age = match with_prev.current().value() {
                TestData::Person(p) => p.age,
                _ => unreachable!(),
            };
            let prev_age = with_prev
                .previous()
                .map(|p| match p.value() {
                    TestData::Person(pp) => pp.age,
                    _ => 0,
                })
                .unwrap_or(0);
            Sequenced::with_timestamp(current_age + prev_age, ts)
        });

    // Act
    subject.send(StreamItem::Value(
        Sequenced::new(TestData::person_charlie()),
    ))?;

    // Assert
    assert_eq!(stream.unwrap_next(200).await.unwrap().into_inner(), 36);

    // Act
    subject.send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;

    // Assert
    assert_eq!(stream.unwrap_next(200).await.unwrap().into_inner(), 62);

    // Act
    subject.send(StreamItem::Error(FluxionError::stream_error("chain fail")))?;

    // Assert
    assert!(matches!(
        stream.unwrap_next(200).await,
        StreamItem::Error(FluxionError::StreamProcessingError { context } ) if context == "chain fail"
    ));
    Ok(())
}

#[tokio::test]
async fn subject_with_previous_computes_age_deltas() -> Result<()> {
    // Arrange
    let subject: FluxionSubject<Sequenced<TestData>> = FluxionSubject::new();

    let mut deltas = subject
        .subscribe()
        .unwrap()
        .combine_with_previous()
        .map_ordered(|pair| {
            let ts = pair.current().timestamp();
            let current_age = match pair.current().value() {
                TestData::Person(p) => p.age,
                _ => 0,
            };
            let prev_age = match pair.previous().as_ref() {
                Some(prev) => match prev.value() {
                    TestData::Person(p) => p.age,
                    _ => 0,
                },
                None => 0,
            };
            Sequenced::with_timestamp(current_age - prev_age, ts)
        });

    // Act
    subject.send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;
    subject.send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?;
    subject.send(StreamItem::Value(Sequenced::new(TestData::person_diane())))?;

    let _ = deltas.unwrap_next(200).await;

    // Assert
    assert_eq!(deltas.unwrap_next(200).await.unwrap().into_inner(), 5);
    assert_eq!(deltas.unwrap_next(200).await.unwrap().into_inner(), 10);
    Ok(())
}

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
    person_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    assert!(matches!(
        composed.unwrap_next(500).await,
        StreamItem::Value(val) if val.previous().is_none() && {
            let state = val.current().clone().into_inner();
            let values = state.values();
            values[0] == TestData::person_alice() && values[1] == TestData::animal_dog()
        }
    ));

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert!(matches!(
        composed.unwrap_next(500).await,
        StreamItem::Value(val) if {
            let prev_state = val.previous().unwrap().clone().into_inner();
            let prev_values = prev_state.values();
            prev_values[0] == TestData::person_alice() && prev_values[1] == TestData::animal_dog()
        } && {
            let curr_state = val.current().clone().into_inner();
            let curr_values = curr_state.values();
            curr_values[0] == TestData::person_bob() && curr_values[1] == TestData::animal_dog()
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
    stream1_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    stream2_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(val) if *val.current().value() == 55 && val.previous().is_none()
    ));

    // Act
    stream1_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(val) if *val.current().value() == 60 && matches!(&val.previous(), Some(prev) if *prev.value() == 55)
    ));

    // Act
    stream2_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(val) if *val.current().value() == 65 && matches!(&val.previous(), Some(prev) if *prev.value() == 60)
    ));

    // Act
    stream1_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    stream2_tx.unbounded_send(Sequenced::new(TestData::person_dave()))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(val) if *val.current().value() == 58 && matches!(&val.previous(), Some(prev) if *prev.value() == 65)
    ));

    // Act
    drop(stream1_tx);
    drop(stream2_tx);

    // Assert
    Ok(())
}

#[tokio::test]
async fn test_combine_with_previous_boundary_empty_string_zero_values() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let mut result = stream.combine_with_previous();

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person(String::new(), 0)))?;

    // Assert
    let item = result.unwrap_next(500).await.unwrap();
    assert_eq!(
        (
            item.previous().map(|s| s.value().clone()),
            item.current().value().clone()
        ),
        (None, TestData::person(String::new(), 0))
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person(String::new(), 0)))?;

    // Assert
    let result2 = result.unwrap_next(500).await.unwrap();
    assert_eq!(
        (
            result2.previous().map(|s| s.value().clone()),
            result2.current().value().clone()
        ),
        (
            Some(TestData::person(String::new(), 0)),
            TestData::person(String::new(), 0)
        )
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    let result3 = result.unwrap_next(500).await.unwrap();
    assert_eq!(
        (
            result3.previous().map(|s| s.value().clone()),
            result3.current().value().clone()
        ),
        (
            Some(TestData::person(String::new(), 0)),
            TestData::person_alice()
        )
    );

    Ok(())
}

#[tokio::test]
async fn test_combine_with_previous_boundary_maximum_concurrent_streams() -> Result<()> {
    // Arrange
    let num_concurrent = 50;
    let mut handles = Vec::new();

    for i in 0..num_concurrent {
        let handle = spawn(async move {
            let (tx, stream) = test_channel();
            let mut result = stream.combine_with_previous();

            // Act
            tx.unbounded_send(Sequenced::new(TestData::person(format!("Person{i}"), i)))
                .unwrap();

            // Assert
            let item = result.unwrap_next(500).await.unwrap();
            assert_eq!(
                (
                    item.previous().map(|s| s.value().clone()),
                    item.current().value().clone()
                ),
                (None, TestData::person(format!("Person{i}"), i))
            );

            // Act
            tx.unbounded_send(Sequenced::new(TestData::person_alice()))
                .unwrap();

            // Assert
            let result2 = result.unwrap_next(500).await.unwrap();
            assert_eq!(
                (
                    result2.previous().map(|s| s.value().clone()),
                    result2.current().value().clone()
                ),
                (
                    Some(TestData::person(format!("Person{i}"), i)),
                    TestData::person_alice()
                )
            );

            // Act
            tx.unbounded_send(Sequenced::new(TestData::person_bob()))
                .unwrap();

            // Assert
            let result3 = result.unwrap_next(500).await.unwrap();
            assert_eq!(
                (
                    result3.previous().map(|s| s.value().clone()),
                    result3.current().value().clone()
                ),
                (Some(TestData::person_alice()), TestData::person_bob())
            );
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.await?;
    }

    Ok(())
}

#[tokio::test]
async fn test_combine_with_previous_error_at_first_item() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result = stream.combine_with_previous();

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("First error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ),);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(2, 2)))?;

    // Assert
    assert!(
        matches!(result.unwrap_next(100).await, StreamItem::Value(_)),
        "Should continue"
    );

    drop(tx);

    Ok(())
}

#[tokio::test]
async fn test_combine_with_previous_for_types() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let mut result = stream.combine_with_previous();

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    let first_result = result.unwrap_next(500).await.unwrap();
    assert_eq!(
        (
            first_result.previous().map(|s| s.value().clone()),
            first_result.current().value().clone()
        ),
        (None, TestData::person_alice())
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    let second_result = result.unwrap_next(500).await.unwrap();
    assert_eq!(
        (
            second_result.previous().map(|s| s.value().clone()),
            second_result.current().value().clone()
        ),
        (Some(TestData::person_alice()), TestData::person_bob())
    );

    Ok(())
}

#[tokio::test]
async fn test_combine_with_previous_high_volume_sequential() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let mut result = stream.combine_with_previous();

    // Act
    for i in 0..200 {
        match i % 3 {
            0 => tx.unbounded_send(Sequenced::new(TestData::person_alice()))?,
            1 => tx.unbounded_send(Sequenced::new(TestData::person_bob()))?,
            _ => tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?,
        }
    }
    drop(tx);

    // Assert
    let first = result.unwrap_next(500).await.unwrap();
    assert_eq!(
        (
            first.previous().map(|s| s.value().clone()),
            first.current().value().clone()
        ),
        (None, TestData::person_alice())
    );
    let second = result.unwrap_next(500).await.unwrap();
    assert_eq!(
        (
            second.previous().map(|s| s.value().clone()),
            second.current().value().clone()
        ),
        (Some(TestData::person_alice()), TestData::person_bob())
    );

    // Act
    let mut last_prev = None;
    let mut last_curr = None;
    for _ in 0..198 {
        let item = result.unwrap_next(500).await.unwrap();
        last_prev = item.previous().map(|s| s.value().clone());
        last_curr = Some(item.current().value().clone());
    }

    // Assert
    result.assert_ended(500).await;
    assert!(last_prev.is_some());
    assert!(last_curr.is_some());

    Ok(())
}

#[tokio::test]
async fn test_combine_with_previous_multiple_errors() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result = stream.combine_with_previous();

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 1)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 1")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(3, 3)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 2")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(5, 5)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    drop(tx);

    Ok(())
}

#[tokio::test]
async fn test_combine_with_previous_multiple_values() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let mut result = stream.combine_with_previous();

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    let first_result = result.unwrap_next(500).await.unwrap();
    assert_eq!(
        (
            first_result.previous().map(|s| s.value().clone()),
            first_result.current().value().clone()
        ),
        (None, TestData::person_alice())
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    let second_result = result.unwrap_next(500).await.unwrap();
    assert_eq!(
        (
            second_result.previous().map(|s| s.value().clone()),
            second_result.current().value().clone()
        ),
        (Some(TestData::person_alice()), TestData::person_bob())
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    let third_result = result.unwrap_next(500).await.unwrap();
    assert_eq!(
        (
            third_result.previous().map(|s| s.value().clone()),
            third_result.current().value().clone()
        ),
        (Some(TestData::person_bob()), TestData::person_charlie())
    );

    Ok(())
}

#[tokio::test]
async fn test_combine_with_previous_no_previous_value_emits() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let mut result = stream.combine_with_previous();

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    let result = result.unwrap_next(500).await.unwrap();
    assert_eq!(
        (
            result.previous().map(|s| s.value().clone()),
            result.current().value().clone()
        ),
        (None, TestData::person_alice())
    );

    Ok(())
}

#[tokio::test]
async fn test_combine_with_previous_preserves_pairing_after_error() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result = stream.combine_with_previous();

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 1)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(30, 3)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(40, 4)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    drop(tx);

    Ok(())
}

#[tokio::test]
async fn test_combine_with_previous_propagates_errors() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result = stream.combine_with_previous();

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 1)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(2, 2)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(4, 4)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    drop(tx);

    Ok(())
}

#[tokio::test]
async fn test_combine_with_previous_single_item_stream_with_error() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result = stream.combine_with_previous();

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    drop(tx);

    Ok(())
}

#[tokio::test]
async fn test_combine_with_previous_single_previous_value() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let mut result = stream.combine_with_previous();

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    let first_result = result.unwrap_next(500).await.unwrap();
    assert_eq!(
        (
            first_result.previous().map(|s| s.value().clone()),
            first_result.current().value().clone()
        ),
        (None, TestData::person_alice())
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    let second_result = result.unwrap_next(500).await.unwrap();
    assert_eq!(
        (
            second_result.previous().map(|s| s.value().clone()),
            second_result.current().value().clone()
        ),
        (Some(TestData::person_alice()), TestData::person_bob())
    );

    Ok(())
}

#[tokio::test]
async fn test_combine_with_previous_single_value_stream() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let mut result = stream.combine_with_previous();

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    drop(tx);

    let item = result.unwrap_next(500).await.unwrap();

    // Assert
    assert_eq!(
        (
            item.previous().map(|s| s.value().clone()),
            item.current().value().clone()
        ),
        (None, TestData::person_alice())
    );

    result.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_combine_with_previous_stream_ends() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let mut result = stream.combine_with_previous();

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    let first_result = result.unwrap_next(500).await.unwrap();
    assert_eq!(
        (
            first_result.previous().map(|s| s.value().clone()),
            first_result.current().value().clone()
        ),
        (None, TestData::person_alice())
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    let second_result = result.unwrap_next(500).await.unwrap();
    assert_eq!(
        (
            second_result.previous().map(|s| s.value().clone()),
            second_result.current().value().clone()
        ),
        (Some(TestData::person_alice()), TestData::person_bob())
    );

    // Act
    drop(tx);

    // Assert
    result.assert_ended(500).await;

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
    person1_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert!(matches!(
        stream.unwrap_next(500).await,
        StreamItem::Value(val) if val.previous().is_none() && *val.current().value() == TestData::person_alice()
    ));

    // Act
    person2_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert!(matches!(
        stream.unwrap_next(500).await,
        StreamItem::Value(val) if *val.current().value() == TestData::person_bob() && matches!(&val.previous(), Some(prev) if *prev.value() == TestData::person_alice())
    ));

    // Act
    person1_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?; // 35

    // Assert
    assert!(matches!(
        stream.unwrap_next(500).await,
        StreamItem::Value(val) if *val.current().value() == TestData::person_charlie() && matches!(&val.previous(), Some(prev) if *prev.value() == TestData::person_bob())
    ));

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_error_propagation_in_composition() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut result = stream
        .distinct_until_changed()
        .filter_ordered(|data| match data {
            TestData::Person(p) => p.age >= 10,
            _ => false,
        })
        .combine_with_previous();

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_alice(),
        1,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(val) if *val.current().value() == TestData::person_alice() && val.previous().is_none()
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_alice(),
        2,
    )))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_bob(),
        4,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(val) if *val.current().value() == TestData::person_bob() && val.previous().as_ref().map(|p| p.value()) == Some(&TestData::person_alice())
    ));

    drop(tx);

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
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    stream.assert_no_element_emitted(500).await;

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert!(matches!(
        stream.unwrap_next(500).await,
        StreamItem::Value(val) if val.previous().is_none() && *val.current().value() == TestData::person_bob()
    ));

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    assert!(matches!(
        stream.unwrap_next(500).await,
        StreamItem::Value(val) if *val.current().value() == TestData::person_charlie() && matches!(&val.previous(), Some(prev) if *prev.value() == TestData::person_bob())
    ));

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_dave()))?;

    // Assert
    assert!(matches!(
        stream.unwrap_next(500).await,
        StreamItem::Value(val) if *val.current().value() == TestData::person_dave() && matches!(&val.previous(), Some(prev) if *prev.value() == TestData::person_charlie())
    ));

    Ok(())
}

#[tokio::test]
async fn test_filter_ordered_then_combine_with_previous_propagates_error() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut result = stream.filter_ordered(|_| true).combine_with_previous();

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "Filter error",
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    Ok(())
}

#[tokio::test]
async fn test_map_ordered_then_combine_with_previous_propagates_error() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut result = stream.map_ordered(|x| x).combine_with_previous();

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Map error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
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
    person_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert!(matches!(
        composed.unwrap_next(500).await,
        StreamItem::Value(val) if val.previous().is_none() && *val.current().value() == TestData::person_alice()
    ));

    // Act
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    assert!(matches!(
        composed.unwrap_next(500).await,
        StreamItem::Value(val) if *val.current().value() == TestData::animal_dog() && matches!(&val.previous(), Some(prev) if *prev.value() == TestData::person_alice())
    ));

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert!(matches!(
        composed.unwrap_next(500).await,
        StreamItem::Value(val) if *val.current().value() == TestData::person_bob() && matches!(&val.previous(), Some(prev) if *prev.value() == TestData::animal_dog())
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
    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    filter_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert!(matches!(
        composed.unwrap_next(500).await,
        StreamItem::Value(val) if val.previous().is_none() && *val.current().value() == TestData::person_alice()
    ));

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    filter_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert!(matches!(
        composed.unwrap_next(500).await,
        StreamItem::Value(val) if *val.current().value() == TestData::person_bob() && matches!(&val.previous(), Some(prev) if *prev.value() == TestData::person_alice())
    ));

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;
    filter_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    assert!(matches!(
        composed.unwrap_next(500).await,
        StreamItem::Value(val) if *val.current().value() == TestData::person_charlie() && matches!(&val.previous(), Some(prev) if *prev.value() == TestData::person_bob())
    ));

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_dave()))?;
    filter_tx.unbounded_send(Sequenced::new(TestData::person_dave()))?;

    // Assert
    assert!(matches!(
        composed.unwrap_next(500).await,
        StreamItem::Value(val) if *val.current().value() == TestData::person_dave() && matches!(&val.previous(), Some(prev) if *prev.value() == TestData::person_charlie())
    ));

    Ok(())
}

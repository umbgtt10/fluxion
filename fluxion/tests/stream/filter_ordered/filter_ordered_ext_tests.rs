// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::fluxion_subject::FluxionSubject;
use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::into_stream::IntoStream;
use fluxion_core::stream_item::StreamItem;
use fluxion_core::timestamped::Timestamped;
use fluxion_rx::stream::combine_latest::combine_latest_ext::CombineLatestExt;
use fluxion_rx::stream::combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt;
use fluxion_rx::stream::distinct_until_changed_by::distinct_until_changed_by_ext::DistinctUntilChangedByExt;
use fluxion_rx::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::stream::merge_with::merged_stream::MergedStream;
use fluxion_rx::stream::ordered_merge::ordered_stream_ext::OrderedStreamExt;
use fluxion_rx::stream::scan_ordered::scan_ordered_ext::ScanOrderedExt;
use fluxion_test_utils::animal::Animal;
use fluxion_test_utils::helpers::{test_channel, test_channel_with_errors, unwrap_value};
use fluxion_test_utils::sequenced::Sequenced;
use fluxion_test_utils::test_data::TestData;
use fluxion_test_utils::test_stream_ext::TestStreamExt;
use futures::StreamExt;

#[tokio::test]
async fn subject_chain_with_filter_and_map() -> Result<()> {
    // Arrange
    let subject: FluxionSubject<Sequenced<TestData>> = FluxionSubject::new();
    let mut stream = subject
        .subscribe()
        .unwrap()
        .filter_ordered(|data| {
            matches!(
                data,
                TestData::Animal(animal) if animal.legs % 2 == 0 && animal.legs >= 4
            )
        })
        .map_ordered(|item| {
            let ts = item.timestamp();
            let mapped = match item.into_inner() {
                TestData::Animal(animal) => TestData::Animal(Animal {
                    species: animal.species,
                    legs: animal.legs * 2,
                }),
                other => other,
            };
            Sequenced::with_timestamp(mapped, ts)
        });

    // Act
    subject.send(StreamItem::Value(Sequenced::new(TestData::animal_spider())))?;
    subject.send(StreamItem::Value(Sequenced::new(TestData::animal_bird())))?;
    subject.send(StreamItem::Value(Sequenced::new(TestData::animal_cat())))?;

    // Assert
    assert!(matches!(
        stream.unwrap_next(200).await.unwrap().into_inner(),
        TestData::Animal(ref animal) if animal.species == "Spider" && animal.legs == 16
    ));

    assert!(matches!(
        stream.unwrap_next(200).await.unwrap().into_inner(),
        TestData::Animal(ref animal) if animal.species == "Cat" && animal.legs == 8
    ));
    Ok(())
}

#[tokio::test]
async fn test_combine_latest_filter_ordered() -> Result<()> {
    // Arrange
    let (p_tx, p_rx) = test_channel::<Sequenced<TestData>>();
    let (a_tx, a_rx) = test_channel::<Sequenced<TestData>>();

    let mut stream = p_rx
        .combine_latest(vec![a_rx], |_| true)
        .filter_ordered(|wrapper| {
            let state = &wrapper.clone().into_inner();
            match &state.values()[0] {
                TestData::Person(p) => p.age > 30,
                _ => false,
            }
        });

    // Act
    p_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    a_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    p_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    assert!(matches!(
        stream.unwrap_next(500).await,
        StreamItem::Value(val) if {
            let state = val.values();
            state[0] == TestData::person_charlie() && state[1] == TestData::animal_dog()
        }
    ));

    // Act
    p_tx.unbounded_send(Sequenced::new(TestData::person_diane()))?;

    // Assert
    assert!(matches!(
        stream.unwrap_next(500).await,
        StreamItem::Value(val) if {
            let state = val.values();
            state[0] == TestData::person_diane()
        }
    ));

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_by_multiple_errors_in_composition() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result = stream
        .distinct_until_changed_by(|a, b| a % 2 == b % 2)
        .map_ordered(|s| {
            let doubled = s.value() * 2;
            Sequenced::new(doubled)
        })
        .filter_ordered(|x| *x > 0);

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
    result.assert_no_element_emitted(100).await;

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 2")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(2, 5)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    Ok(())
}

#[tokio::test]
async fn test_filter_ordered_age_threshold() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let mut result = stream.filter_ordered(|data| match data {
        TestData::Person(p) => p.age > 30,
        _ => false,
    });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_diane()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::person_charlie()
    );
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::person_diane()
    );

    Ok(())
}

#[tokio::test]
async fn test_filter_ordered_all_filtered_except_error() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result = stream.filter_ordered(|x| x % 2 == 0);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 1)))?;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(5, 3)))?;
    drop(tx);

    // Assert
    result.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_filter_ordered_all_filtered_out() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let mut result = stream.filter_ordered(|_| false);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    drop(tx);

    // Assert
    result.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_filter_ordered_alternating_pattern() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();

    let mut count = 0;
    let mut result = stream.filter_ordered(move |data| {
        if matches!(data, TestData::Person(_)) {
            count += 1;
            count % 2 == 1
        } else {
            false
        }
    });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_diane()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::person_alice()
    );
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::person_charlie()
    );

    Ok(())
}

#[tokio::test]
async fn test_filter_ordered_basic_predicate() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let mut result = stream.filter_ordered(|data| matches!(data, TestData::Person(_)));

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::person_alice()
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::person_bob()
    );

    Ok(())
}

#[tokio::test]
async fn test_filter_ordered_chain_with_map_after_error() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result = stream
        .filter_ordered(|x| *x >= 20)
        .combine_with_previous()
        .map_ordered(|x| Sequenced::new(x.current().value() / 10));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 1)))?;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(20, 2)))?;

    // Assert
    assert!(matches!(result.next().await.unwrap(), StreamItem::Value(ref v) if *v.value() == 2));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(30, 3)))?;

    // Assert
    assert!(matches!(result.next().await.unwrap(), StreamItem::Value(ref v) if *v.value() == 3));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(40, 4)))?;

    // Assert
    assert!(matches!(result.next().await.unwrap(), StreamItem::Value(ref v) if *v.value() == 4));

    Ok(())
}

#[tokio::test]
async fn test_filter_ordered_complex_predicate() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let mut result = stream.filter_ordered(|data| match data {
        TestData::Person(p) => p.age >= 30 && p.age <= 40,
        TestData::Animal(_) => true,
        _ => false,
    });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    tx.unbounded_send(Sequenced::new(TestData::plant_rose()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_diane()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::person_bob()
    );
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::animal_dog()
    );
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::person_diane()
    );

    Ok(())
}

#[tokio::test]
async fn test_filter_ordered_empty_stream() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream.filter_ordered(|_| true);

    // Act
    drop(tx);

    // Assert
    result.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_filter_ordered_error_at_start() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result = stream.filter_ordered(|x| *x > 1);

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(2, 2)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(ref v) if *v.value() == 2
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(3, 3)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(ref v) if *v.value() == 3
    ));

    Ok(())
}

#[tokio::test]
async fn test_filter_ordered_multiple_types() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let mut result = stream.filter_ordered(|data| matches!(data, TestData::Animal(_)));

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    tx.unbounded_send(Sequenced::new(TestData::plant_rose()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_spider()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::animal_dog()
    );
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::animal_spider()
    );

    Ok(())
}

#[tokio::test]
async fn test_filter_ordered_none_filtered() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let mut result = stream.filter_ordered(|_| true);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    tx.unbounded_send(Sequenced::new(TestData::plant_rose()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::person_alice()
    );
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::animal_dog()
    );
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::plant_rose()
    );

    Ok(())
}

#[tokio::test]
async fn test_filter_ordered_predicate_after_error() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result = stream.filter_ordered(|x| *x > 18);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 1)))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(15, 2)))?;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(20, 3)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(ref v) if *v.value() == 20
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(25, 4)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(ref v) if *v.value() == 25
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(30, 5)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(ref v) if *v.value() == 30
    ));

    Ok(())
}

#[tokio::test]
async fn test_filter_ordered_preserves_ordering() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();

    let mut result = stream.filter_ordered(|data| match data {
        TestData::Person(p) => p.age % 2 == 0,
        _ => false,
    });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_diane()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_dave()))?;

    // Assert
    let r1 = unwrap_value(Some(result.unwrap_next(500).await));
    let r2 = unwrap_value(Some(result.unwrap_next(500).await));
    let r3 = unwrap_value(Some(result.unwrap_next(500).await));

    assert_eq!(*r1.value(), TestData::person_bob());
    assert_eq!(*r2.value(), TestData::person_diane());
    assert_eq!(*r3.value(), TestData::person_dave());
    assert!(r1.timestamp() < r2.timestamp());
    assert!(r2.timestamp() < r3.timestamp());

    Ok(())
}

#[tokio::test]
async fn test_filter_ordered_propagates_errors() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result = stream.filter_ordered(|x| x % 2 == 0);

    // Act:
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 1)))?;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(2, 2)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(v) if *v.value() == 2
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(3, 3)))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(4, 4)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(ref v) if *v.value() == 4
    ));

    Ok(())
}

#[tokio::test]
async fn test_filter_ordered_single_item() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let mut result = stream.filter_ordered(|data| matches!(data, TestData::Person(_)));

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    drop(tx);

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::person_alice()
    );
    result.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_filter_ordered_with_pattern_matching() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let mut result = stream.filter_ordered(|data| match data {
        TestData::Person(p) => p.name.starts_with('A') || p.name.starts_with('D'),
        _ => false,
    });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_dave()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_diane()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::person_alice()
    );
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::person_dave()
    );
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::person_diane()
    );

    Ok(())
}

#[tokio::test]
async fn test_merge_with_chaining_filter_ordered() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();

    let mut result = MergedStream::seed::<Sequenced<usize>>(0)
        .merge_with(stream, |_item: TestData, state| {
            *state += 1;
            *state
        })
        .into_stream()
        .filter_ordered(|&value| value > 2);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    result.assert_no_element_emitted(500).await;

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    result.assert_no_element_emitted(500).await;

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(500).await,
        StreamItem::Value(val) if *val.value() == 3
    ));

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_dave()))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(500).await,
        StreamItem::Value(val) if *val.value() == 4
    ));

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_filter_ordered() -> Result<()> {
    // Arrange
    let (s1_tx, s1_rx) = test_channel::<Sequenced<TestData>>();
    let (s2_tx, s2_rx) = test_channel::<Sequenced<TestData>>();

    let mut stream = s1_rx
        .ordered_merge(vec![s2_rx])
        .filter_ordered(|test_data| !matches!(test_data, TestData::Animal(_)));

    // Act
    s1_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert!(matches!(
        stream.unwrap_next(500).await,
        StreamItem::Value(val) if *val.value() == TestData::person_alice()
    ));

    // Act
    s2_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    s1_tx.unbounded_send(Sequenced::new(TestData::plant_rose()))?;

    // Assert
    assert!(matches!(
        stream.unwrap_next(500).await,
        StreamItem::Value(val) if *val.value() == TestData::plant_rose()
    ));

    // Act
    s2_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert!(matches!(
        stream.unwrap_next(500).await,
        StreamItem::Value(val) if *val.value() == TestData::person_bob()
    ));

    Ok(())
}

#[tokio::test]
async fn test_scan_ordered_composed_with_filter() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();

    let accumulator = |count: &mut i32, _: &TestData| {
        *count += 1;
        *count
    };

    let mut result = stream
        .scan_ordered::<Sequenced<i32>, _, _>(0, accumulator)
        .filter_ordered(|count| count % 2 == 0);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    result.assert_no_element_emitted(500).await;

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(500).await,
        StreamItem::Value(val) if *val.value() == 2
    ));

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    result.assert_no_element_emitted(500).await;

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_dave()))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(500).await,
        StreamItem::Value(val) if *val.value() == 4
    ));

    Ok(())
}

#[tokio::test]
async fn test_scan_ordered_error_propagation_with_filter() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();

    let accumulator = |count: &mut i32, _value: &i32| {
        *count += 1;
        *count
    };

    let mut result = stream
        .scan_ordered::<Sequenced<i32>, _, _>(0, accumulator)
        .filter_ordered(|count| count % 2 == 0);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(100, 1)))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(200, 2)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(ref v) if *v.value() == 2
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(300, 4)))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(400, 5)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(ref v) if *v.value() == 4
    ));

    Ok(())
}

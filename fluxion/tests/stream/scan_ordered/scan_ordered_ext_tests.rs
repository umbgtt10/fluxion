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
use fluxion_rx::stream::combined_state::CombinedState;
use fluxion_rx::stream::distinct_until_changed::distinct_until_changed_ext::DistinctUntilChangedExt;
use fluxion_rx::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::stream::ordered_merge::ordered_stream_ext::OrderedStreamExt;
use fluxion_rx::stream::scan_ordered::scan_ordered_ext::ScanOrderedExt;
use fluxion_test_utils::helpers::{
    assert_no_element_emitted, assert_stream_ended, test_channel, test_channel_with_errors,
    unwrap_stream, unwrap_value,
};
use fluxion_test_utils::person::Person;
use fluxion_test_utils::sequenced::Sequenced;
use fluxion_test_utils::test_data::{
    animal_ant, animal_dog, animal_spider, person_alice, person_bob, person_charlie, person_dave,
    TestData,
};

#[tokio::test]
async fn subject_scan_and_distinct_detects_unique_leg_totals() -> Result<()> {
    // Arrange
    // Combine scan_ordered with distinct_until_changed to emit unique cumulative legs.
    let subject: FluxionSubject<Sequenced<TestData>> = FluxionSubject::new();

    let mut uniques = subject
        .subscribe()
        .unwrap()
        .scan_ordered::<Sequenced<u32>, _, _>(0u32, |acc, data| {
            let legs = match data {
                TestData::Animal(animal) => animal.legs,
                _ => 0,
            };
            *acc += legs;
            *acc
        })
        .distinct_until_changed();

    // Act
    subject.send(StreamItem::Value(Sequenced::new(animal_dog())))?;

    // Assert
    assert_eq!(
        unwrap_stream(&mut uniques, 200).await.unwrap().into_inner(),
        4
    );

    // Act
    subject.send(StreamItem::Value(Sequenced::new(animal_ant())))?;

    // Assert
    assert_eq!(
        unwrap_stream(&mut uniques, 200).await.unwrap().into_inner(),
        10
    );

    // Act
    subject.send(StreamItem::Value(Sequenced::new(animal_ant())))?;

    // Assert
    assert_eq!(
        unwrap_stream(&mut uniques, 200).await.unwrap().into_inner(),
        16
    );

    // Act
    subject.send(StreamItem::Value(Sequenced::new(animal_ant())))?;

    // Assert
    assert_eq!(
        unwrap_stream(&mut uniques, 200).await.unwrap().into_inner(),
        22
    );

    // Act
    subject.send(StreamItem::Value(Sequenced::new(animal_spider())))?;

    // Assert
    assert_eq!(
        unwrap_stream(&mut uniques, 200).await.unwrap().into_inner(),
        30
    );

    Ok(())
}

#[tokio::test]
async fn test_chained_scan_ordered_error_propagation() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<Person>>();

    let mut result = stream
        .scan_ordered::<Sequenced<u32>, _, _>(0, |sum: &mut u32, value: &Person| {
            *sum += value.age;
            *sum
        })
        .scan_ordered(0, |count: &mut i32, _sum: &u32| {
            *count += 1;
            *count
        });

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        Person::new("Alice".to_string(), 10),
        1,
    )))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<i32>, _>(&mut result, 100).await,
        StreamItem::Value(ref v) if *v.value() == 1
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        Person::new("Bob".to_string(), 20),
        3,
    )))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(ref v) if *v.value() == 2
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        Person::new("Charlie".to_string(), 30),
        4,
    )))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(ref v) if *v.value() == 3
    ));

    Ok(())
}

#[tokio::test]
async fn test_combine_latest_scan_ordered_total_age() -> Result<()> {
    // Arrange
    let (person_tx, person_rx) = test_channel::<Sequenced<TestData>>();
    let (animal_tx, animal_rx) = test_channel::<Sequenced<TestData>>();

    let person_stream = person_rx;
    let animal_stream = animal_rx;

    let combine_filter = |_: &CombinedState<TestData, u64>| true;

    let mut stream = person_stream
        .combine_latest(vec![animal_stream], combine_filter)
        .scan_ordered(
            0u32,
            |total_age: &mut u32, state: &CombinedState<TestData, u64>| {
                let values = state.values();
                let current_sum: u32 = values
                    .iter()
                    .map(|v| match v {
                        TestData::Person(p) => p.age,
                        _ => 0,
                    })
                    .sum();
                *total_age += current_sum;
                *total_age
            },
        );

    // Act
    person_tx.unbounded_send(Sequenced::new(person_alice()))?;
    animal_tx.unbounded_send(Sequenced::new(animal_dog()))?;

    // Assert
    assert_eq!(
        *unwrap_value::<Sequenced<u32>>(Some(unwrap_stream(&mut stream, 500).await)).value(),
        25
    );

    // Act
    person_tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    assert_eq!(
        *unwrap_value::<Sequenced<u32>>(Some(unwrap_stream(&mut stream, 500).await)).value(),
        55
    );

    // Act
    person_tx.unbounded_send(Sequenced::new(person_charlie()))?;

    // Assert
    assert_eq!(
        *unwrap_value::<Sequenced<u32>>(Some(unwrap_stream(&mut stream, 500).await)).value(),
        90
    );

    Ok(())
}

#[tokio::test]
async fn test_filter_ordered_error_propagation_into_scan_ordered() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<Person>>();

    let mut result =
        stream
            .filter_ordered(|val| val.age > 10)
            .scan_ordered(0, |count: &mut i32, _: &Person| {
                *count += 1;
                *count
            });

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        Person::new("Alice".to_string(), 5),
        1,
    )))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        Person::new("Bob".to_string(), 15),
        2,
    )))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<i32>, _>(&mut result, 100).await,
        StreamItem::Value(ref v) if *v.value() == 1
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        Person::new("Charlie".to_string(), 20),
        4,
    )))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(ref v) if *v.value() == 2
    ));

    Ok(())
}

#[tokio::test]
async fn test_map_ordered_error_propagation_into_scan_ordered() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<Person>>();

    let mut result = stream
        .map_ordered(|val: Sequenced<Person>| {
            let mut p = val.into_inner();
            p.age *= 2;
            Sequenced::new(p)
        })
        .scan_ordered(0, |sum: &mut u32, val: &Person| {
            *sum += val.age;
            *sum
        });

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        Person::new("Alice".to_string(), 10),
        1,
    )))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<u32>, _>(&mut result, 100).await,
        StreamItem::Value(ref v) if *v.value() == 20
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        Person::new("Bob".to_string(), 5),
        3,
    )))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(ref v) if *v.value() == 30
    ));

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_scan_ordered_name_change() -> Result<()> {
    // Arrange
    let (s1_tx, s1_rx) = test_channel::<Sequenced<TestData>>();
    let (s2_tx, s2_rx) = test_channel::<Sequenced<TestData>>();

    let mut stream = s1_rx.ordered_merge(vec![s2_rx]).scan_ordered(
        None::<String>,
        |last_name: &mut Option<String>, item: &TestData| {
            let current_name = match item {
                TestData::Person(p) => p.name.clone(),
                _ => "Unknown".to_string(),
            };
            let result = match last_name {
                Some(prev) if prev != &current_name => {
                    format!("Name changed from {} to {}", prev, current_name)
                }
                Some(_) => format!("Same name: {}", current_name),
                None => format!("First entry: {}", current_name),
            };
            *last_name = Some(current_name);
            result
        },
    );

    // Act
    s1_tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    assert_eq!(
        unwrap_value::<Sequenced<String>>(Some(unwrap_stream(&mut stream, 500).await)).value(),
        "First entry: Alice"
    );

    // Act
    s2_tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    assert_eq!(
        unwrap_value::<Sequenced<String>>(Some(unwrap_stream(&mut stream, 500).await)).value(),
        "Same name: Alice"
    );

    // Act
    s1_tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    assert_eq!(
        unwrap_value::<Sequenced<String>>(Some(unwrap_stream(&mut stream, 500).await)).value(),
        "Name changed from Alice to Bob"
    );

    Ok(())
}

#[tokio::test]
async fn test_scan_ordered_alternating_values_and_errors() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.scan_ordered(0u32, |total, data| {
        if let TestData::Person(p) = data {
            *total += p.age;
        }
        *total
    });

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_alice())))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<u32>, _>(&mut result, 100).await,
        StreamItem::Value(ref v) if *v.value() == 25
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 1")))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<u32>, _>(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_bob())))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<u32>, _>(&mut result, 100).await,
        StreamItem::Value(ref v) if *v.value() == 55
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 2")))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<u32>, _>(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_charlie())))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<u32>, _>(&mut result, 100).await,
        StreamItem::Value(ref v) if *v.value() == 90
    ));

    Ok(())
}

#[tokio::test]
async fn test_scan_ordered_average_age() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut averages =
        stream.scan_ordered((0u32, 0u32), |state: &mut (u32, u32), data: &TestData| {
            if let TestData::Person(p) = data {
                state.0 += p.age;
                state.1 += 1;
            }
            if state.1 > 0 {
                state.0 / state.1
            } else {
                0
            }
        });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?; // age 25
    let result = unwrap_value(Some(
        unwrap_stream::<Sequenced<u32>, _>(&mut averages, 500).await,
    ));

    // Assert
    assert_eq!(result.into_inner(), 25);

    // Act
    tx.unbounded_send(Sequenced::new(person_bob()))?; // age 30
    let result = unwrap_stream(&mut averages, 500).await.unwrap();

    // Assert
    assert_eq!(result.into_inner(), 27); // (25+30)/2

    // Act
    tx.unbounded_send(Sequenced::new(person_charlie()))?; // age 35
    let result = unwrap_stream(&mut averages, 500).await.unwrap();

    // Assert
    assert_eq!(result.into_inner(), 30); // (25+30+35)/3

    // Act
    drop(tx);

    // Assert
    assert_stream_ended(&mut averages, 100).await;

    Ok(())
}

#[tokio::test]
async fn test_scan_ordered_build_roster() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut roster = stream.scan_ordered(String::new(), |acc, data| {
        if !acc.is_empty() {
            acc.push_str(", ");
        }
        acc.push_str(&data.to_string());
        acc.clone()
    });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;
    let result = unwrap_value(Some(
        unwrap_stream::<Sequenced<String>, _>(&mut roster, 500).await,
    ));

    // Assert
    assert_eq!(result.into_inner(), "Person[name=Alice, age=25]");

    // Act
    tx.unbounded_send(Sequenced::new(person_bob()))?;
    let result = unwrap_stream(&mut roster, 500).await.unwrap();

    // Assert
    assert_eq!(
        result.into_inner(),
        "Person[name=Alice, age=25], Person[name=Bob, age=30]"
    );

    // Act
    drop(tx);

    // Assert
    assert_stream_ended(&mut roster, 100).await;

    Ok(())
}

#[tokio::test]
async fn test_scan_ordered_chained() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();

    let mut result = stream
        .scan_ordered::<Sequenced<i32>, _, _>(0, |sum: &mut i32, value: &TestData| {
            if let TestData::Person(p) = value {
                *sum += p.age as i32;
            }
            *sum
        })
        .scan_ordered(0, |count: &mut i32, _sum: &i32| {
            *count += 1;
            *count
        });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(
            unwrap_stream::<Sequenced<i32>, _>(&mut result, 500).await,
        ))
        .value(),
        1
    );

    // Act
    tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        2
    );

    // Act
    tx.unbounded_send(Sequenced::new(person_charlie()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        3
    );

    Ok(())
}

#[tokio::test]
async fn test_scan_ordered_collect_names() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut names = stream.scan_ordered(Vec::<String>::new(), |list, data| {
        if let TestData::Person(p) = data {
            list.push(p.name.clone());
        }
        list.clone()
    });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    let result = unwrap_value(Some(
        unwrap_stream::<Sequenced<Vec<String>>, _>(&mut names, 500).await,
    ));
    assert_eq!(result.into_inner(), vec!["Alice"]);

    // Act
    tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    let result = unwrap_stream::<Sequenced<Vec<String>>, _>(&mut names, 500)
        .await
        .unwrap();
    assert_eq!(result.into_inner(), vec!["Alice", "Bob"]);

    // Act
    tx.unbounded_send(Sequenced::new(person_charlie()))?;

    // Assert
    let result = unwrap_stream::<Sequenced<Vec<String>>, _>(&mut names, 500)
        .await
        .unwrap();
    assert_eq!(result.into_inner(), vec!["Alice", "Bob", "Charlie"]);

    // Act
    drop(tx);

    // Assert
    assert_stream_ended(&mut names, 100).await;

    Ok(())
}

#[tokio::test]
async fn test_scan_ordered_composed_with_map_ordered() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();

    let mut result = stream.map_ordered(|_item| Sequenced::new(10)).scan_ordered(
        0,
        |sum: &mut i32, value: &i32| {
            *sum += value;
            *sum
        },
    );

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(
            unwrap_stream::<Sequenced<i32>, _>(&mut result, 500).await
        ))
        .value(),
        10
    );

    // Act
    tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        20
    );

    // Act
    tx.unbounded_send(Sequenced::new(person_charlie()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        30
    );

    Ok(())
}

#[tokio::test]
async fn test_scan_ordered_count_people() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();

    let mut counts = stream.scan_ordered(0, |count: &mut i32, _: &TestData| {
        *count += 1;
        *count
    });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    let result = unwrap_stream::<Sequenced<i32>, _>(&mut counts, 500)
        .await
        .unwrap();
    assert_eq!(result.into_inner(), 1);

    // Act
    tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    let result = unwrap_stream::<Sequenced<i32>, _>(&mut counts, 500)
        .await
        .unwrap();
    assert_eq!(result.into_inner(), 2);

    // Act
    tx.unbounded_send(Sequenced::new(person_charlie()))?;

    // Assert
    let result = unwrap_stream::<Sequenced<i32>, _>(&mut counts, 500)
        .await
        .unwrap();
    assert_eq!(result.into_inner(), 3);

    // Act
    drop(tx);

    // Assert
    assert_stream_ended(&mut counts, 100).await;

    Ok(())
}

#[tokio::test]
async fn test_scan_ordered_empty_stream() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut counts = stream.scan_ordered(0, |count, _| {
        *count += 1;
        *count
    });

    // Act
    drop(tx);

    // Assert
    assert_stream_ended::<_, StreamItem<Sequenced<i32>>>(&mut counts, 100).await;

    Ok(())
}

#[tokio::test]
async fn test_scan_ordered_error_at_start() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.scan_ordered(100, |count, _| {
        *count += 1;
        *count
    });

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "Initial error",
    )))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<i32>, _>(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_alice())))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<i32>, _>(&mut result, 100).await,
        StreamItem::Value(ref v) if *v.value() == 101
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_bob())))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<i32>, _>(&mut result, 100).await,
        StreamItem::Value(ref v) if *v.value() == 102
    ));

    Ok(())
}

#[tokio::test]
async fn test_scan_ordered_error_between_values() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.scan_ordered(Vec::<TestData>::new(), |list, data| {
        list.push(data.clone());
        list.clone()
    });

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_alice())))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<Vec<TestData>>, _>(&mut result, 100).await,
        StreamItem::Value(ref v) if *v.value() == vec![person_alice()]
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<Vec<TestData>>, _>(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_bob())))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<Vec<TestData>>, _>(&mut result, 100).await,
        StreamItem::Value(ref v) if *v.value() == vec![person_alice(), person_bob()]
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 2")))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<Vec<TestData>>, _>(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_charlie())))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<Vec<TestData>>, _>(&mut result, 100).await,
        StreamItem::Value(ref v) if *v.value() == vec![person_alice(), person_bob(), person_charlie()]
    ));

    Ok(())
}

#[tokio::test]
async fn test_scan_ordered_error_doesnt_reset_complex_state() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.scan_ordered(
        (u32::MAX, u32::MIN),
        |state: &mut (u32, u32), data: &TestData| {
            if let TestData::Person(p) = data {
                state.0 = state.0.min(p.age);
                state.1 = state.1.max(p.age);
            }
            *state
        },
    );

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_alice())))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<(u32, u32)>, _>(&mut result, 100).await,
        StreamItem::Value(ref v) if *v.value() == (25, 25)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_bob())))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<(u32, u32)>, _>(&mut result, 100).await,
        StreamItem::Value(ref v) if *v.value() == (25, 30)
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<(u32, u32)>, _>(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_charlie())))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<(u32, u32)>, _>(&mut result, 100).await,
        StreamItem::Value(ref v) if *v.value() == (25, 35)
    ));

    Ok(())
}

#[tokio::test]
async fn test_scan_ordered_error_with_string_accumulation() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.scan_ordered(String::new(), |acc, data| {
        if !acc.is_empty() {
            acc.push_str(", ");
        }
        acc.push_str(&data.to_string());
        acc.clone()
    });

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_alice())))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<String>, _>(&mut result, 100).await,
        StreamItem::Value(ref v) if v.value() == "Person[name=Alice, age=25]"
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<String>, _>(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_bob())))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<String>, _>(&mut result, 100).await,
        StreamItem::Value(ref v) if v.value() == "Person[name=Alice, age=25], Person[name=Bob, age=30]"
    ));

    Ok(())
}

#[tokio::test]
async fn test_scan_ordered_error_with_type_transformation() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.scan_ordered(0, |count: &mut i32, data: &TestData| {
        *count += 1;
        format!("Item #{}: {}", count, data)
    });

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_alice())))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<String>, _>(&mut result, 100).await,
        StreamItem::Value(ref v) if v.value() == "Item #1: Person[name=Alice, age=25]"
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<String>, _>(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_bob())))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<String>, _>(&mut result, 100).await,
        StreamItem::Value(ref v) if v.value() == "Item #2: Person[name=Bob, age=30]"
    ));

    Ok(())
}

#[tokio::test]
async fn test_scan_ordered_format_summary() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut summaries = stream.scan_ordered(0, |count: &mut i32, data: &TestData| {
        *count += 1;
        format!("Item #{}: {}", count, data)
    });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;
    let result = unwrap_value(Some(
        unwrap_stream::<Sequenced<String>, _>(&mut summaries, 500).await,
    ));

    // Assert
    assert_eq!(result.into_inner(), "Item #1: Person[name=Alice, age=25]");

    // Act
    tx.unbounded_send(Sequenced::new(person_bob()))?;
    let result = unwrap_stream(&mut summaries, 500).await.unwrap();

    // Assert
    assert_eq!(result.into_inner(), "Item #2: Person[name=Bob, age=30]");

    // Act
    drop(tx);

    // Assert
    assert_stream_ended(&mut summaries, 100).await;

    Ok(())
}

#[tokio::test]
async fn test_scan_ordered_min_max_age() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut age_range = stream.scan_ordered((u32::MAX, u32::MIN), |state, data| {
        if let TestData::Person(p) = data {
            state.0 = state.0.min(p.age);
            state.1 = state.1.max(p.age);
        }
        *state
    });

    // Act
    tx.unbounded_send(Sequenced::new(person_bob()))?; // age 30
    let result = unwrap_value(Some(
        unwrap_stream::<Sequenced<(u32, u32)>, _>(&mut age_range, 500).await,
    ));

    // Assert
    assert_eq!(result.into_inner(), (30, 30));

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?; // age 25
    let result = unwrap_stream(&mut age_range, 500).await.unwrap();

    // Assert
    assert_eq!(result.into_inner(), (25, 30));

    // Act
    tx.unbounded_send(Sequenced::new(person_charlie()))?; // age 35
    let result = unwrap_stream(&mut age_range, 500).await.unwrap();

    // Assert
    assert_eq!(result.into_inner(), (25, 35));

    // Act
    drop(tx);

    // Assert
    assert_stream_ended(&mut age_range, 100).await;

    Ok(())
}

#[tokio::test]
async fn test_scan_ordered_multiple_consecutive_errors() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.scan_ordered(Vec::<String>::new(), |names, data| {
        if let TestData::Person(p) = data {
            names.push(p.name.clone());
        }
        names.clone()
    });

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_alice())))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<Vec<String>>, _>(&mut result, 100).await,
        StreamItem::Value(ref v) if *v.value() == vec!["Alice"]
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 1")))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<Vec<String>>, _>(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 2")))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<Vec<String>>, _>(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 3")))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<Vec<String>>, _>(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_bob())))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<Vec<String>>, _>(&mut result, 100).await,
        StreamItem::Value(ref v) if *v.value() == vec!["Alice", "Bob"]
    ));

    Ok(())
}

#[tokio::test]
async fn test_scan_ordered_multiple_people() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut history = stream.scan_ordered(Vec::<TestData>::new(), |list, data| {
        list.push(data.clone());
        list.clone()
    });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;
    let result = unwrap_value(Some(
        unwrap_stream::<Sequenced<Vec<TestData>>, _>(&mut history, 500).await,
    ));

    // Assert
    assert_eq!(result.into_inner(), vec![person_alice()]);

    // Act
    tx.unbounded_send(Sequenced::new(person_bob()))?;
    let result = unwrap_stream(&mut history, 500).await.unwrap();

    // Assert
    assert_eq!(result.into_inner(), vec![person_alice(), person_bob()]);

    // Act
    tx.unbounded_send(Sequenced::new(person_charlie()))?;
    let result = unwrap_stream(&mut history, 500).await.unwrap();

    // Assert
    assert_eq!(
        result.into_inner(),
        vec![person_alice(), person_bob(), person_charlie()]
    );

    // Act
    tx.unbounded_send(Sequenced::new(person_dave()))?;
    let result = unwrap_stream(&mut history, 500).await.unwrap();

    // Assert
    assert_eq!(
        result.into_inner(),
        vec![
            person_alice(),
            person_bob(),
            person_charlie(),
            person_dave()
        ]
    );

    // Act
    drop(tx);

    // Assert
    assert_stream_ended(&mut history, 100).await;

    Ok(())
}

#[tokio::test]
async fn test_scan_ordered_only_errors() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.scan_ordered(0, |count, _| {
        *count += 1;
        *count
    });

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 1")))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<i32>, _>(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 2")))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<i32>, _>(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 3")))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<i32>, _>(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    Ok(())
}

#[tokio::test]
async fn test_scan_ordered_propagates_errors() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.scan_ordered(0, |count, _| {
        *count += 1;
        *count
    });

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_alice())))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<i32>, _>(&mut result, 100).await,
        StreamItem::Value(ref v) if *v.value() == 1
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Test error")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_bob())))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<i32>, _>(&mut result, 100).await,
        StreamItem::Value(ref v) if *v.value() == 2
    ));

    Ok(())
}

#[tokio::test]
async fn test_scan_ordered_single_element() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut counts = stream.scan_ordered(100, |count, _| {
        *count += 1;
        *count
    });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    let result = unwrap_value(Some(
        unwrap_stream::<Sequenced<i32>, _>(&mut counts, 500).await,
    ));
    assert_eq!(result.into_inner(), 101);

    drop(tx);
    assert_stream_ended(&mut counts, 100).await;

    Ok(())
}

#[tokio::test]
async fn test_scan_ordered_timestamp_preservation() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut counts = stream.scan_ordered(0, |count, _| {
        *count += 1;
        *count
    });

    // Act
    tx.unbounded_send(Sequenced::with_timestamp(person_alice(), 100))?;
    let result1 = unwrap_value(Some(
        unwrap_stream::<Sequenced<i32>, _>(&mut counts, 500).await,
    ));

    tx.unbounded_send(Sequenced::with_timestamp(person_bob(), 200))?;
    let result2 = unwrap_value(Some(
        unwrap_stream::<Sequenced<i32>, _>(&mut counts, 500).await,
    ));

    tx.unbounded_send(Sequenced::with_timestamp(person_charlie(), 300))?;
    let result3 = unwrap_value(Some(
        unwrap_stream::<Sequenced<i32>, _>(&mut counts, 500).await,
    ));

    // Assert: Timestamps are preserved from source
    assert_eq!(result1.timestamp(), 100);
    assert_eq!(result1.into_inner(), 1);

    assert_eq!(result2.timestamp(), 200);
    assert_eq!(result2.into_inner(), 2);

    assert_eq!(result3.timestamp(), 300);
    assert_eq!(result3.into_inner(), 3);

    Ok(())
}

#[tokio::test]
async fn test_scan_ordered_total_age() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut total_ages = stream.scan_ordered(0u32, |total, data| {
        if let TestData::Person(p) = data {
            *total += p.age;
        }
        *total
    });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?; // age 25
    let result = unwrap_value(Some(
        unwrap_stream::<Sequenced<u32>, _>(&mut total_ages, 500).await,
    ));

    // Assert
    assert_eq!(result.into_inner(), 25);

    // Act
    tx.unbounded_send(Sequenced::new(person_bob()))?; // age 30
    let result = unwrap_stream::<Sequenced<u32>, _>(&mut total_ages, 500)
        .await
        .unwrap();

    // Assert
    assert_eq!(result.into_inner(), 55);

    // Act
    tx.unbounded_send(Sequenced::new(person_charlie()))?; // age 35
    let result = unwrap_stream::<Sequenced<u32>, _>(&mut total_ages, 500)
        .await
        .unwrap();

    // Assert
    assert_eq!(result.into_inner(), 90);

    // Act
    drop(tx);

    // Assert
    assert_stream_ended(&mut total_ages, 100).await;

    Ok(())
}

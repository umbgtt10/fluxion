// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::fluxion_subject::FluxionSubject;
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::stream::combine_latest::combine_latest_ext::CombineLatestExt;
use fluxion_rx::stream::combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt;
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
    animal_dog, person_alice, person_bob, person_charlie, person_dave, plant_rose, TestData,
};

#[tokio::test]
async fn subject_at_start_map_and_filter() -> Result<()> {
    // Arrange
    let subject: FluxionSubject<Sequenced<TestData>> = FluxionSubject::new();
    let (other_tx, other_rx) = test_channel::<Sequenced<TestData>>();

    let mut stream = subject
        .subscribe()
        .unwrap()
        .combine_latest(vec![other_rx], |_| true)
        .map_ordered(|combined| {
            let person = combined.values()[0].clone();
            let updated = match person {
                TestData::Person(p) => TestData::Person(Person::new(p.name, p.age + 5)),
                other => other,
            };
            Sequenced::new(updated)
        })
        .filter_ordered(|data| matches!(data, TestData::Person(person) if person.age > 30));

    // Act
    subject.send(StreamItem::Value(Sequenced::new(person_alice())))?;
    subject.send(StreamItem::Value(Sequenced::new(person_bob())))?;
    subject.send(StreamItem::Value(Sequenced::new(person_charlie())))?;
    other_tx.unbounded_send(Sequenced::new(person_alice()))?;
    assert!(matches!(
        unwrap_stream(&mut stream, 200).await.unwrap().into_inner(),
        TestData::Person(ref person) if person.name == "Charlie" && person.age == 40
    ));

    // Assert
    other_tx.unbounded_send(Sequenced::new(person_bob()))?;
    assert!(matches!(
        unwrap_stream(&mut stream, 200).await.unwrap().into_inner(),
        TestData::Person(ref person) if person.name == "Charlie" && person.age == 40
    ));

    other_tx.unbounded_send(Sequenced::new(person_charlie()))?;
    assert!(matches!(
        unwrap_stream(&mut stream, 200).await.unwrap().into_inner(),
        TestData::Person(ref person) if person.name == "Charlie" && person.age == 40
    ));

    assert_no_element_emitted(&mut stream, 100).await;
    Ok(())
}

#[tokio::test]
async fn test_combine_latest_combine_with_previous_map_ordered() -> Result<()> {
    // Arrange
    let (person_tx, person_rx) = test_channel::<Sequenced<TestData>>();
    let (animal_tx, animal_rx) = test_channel::<Sequenced<TestData>>();

    let person_stream = person_rx;
    let animal_stream = animal_rx;

    let mut stream = person_stream
        .combine_latest(vec![animal_stream], |_| true)
        .combine_with_previous()
        .map_ordered(|stream_item| {
            let item = stream_item;
            let curr_state = item.current().values();
            let count = curr_state.len();
            Sequenced::new(format!("Combined {} streams", count))
        });

    // Act
    person_tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    animal_tx.unbounded_send(Sequenced::new(animal_dog()))?;
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut stream, 500).await)).value(),
        "Combined 2 streams"
    );

    // Act
    person_tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut stream, 500).await)).value(),
        "Combined 2 streams"
    );

    Ok(())
}

#[tokio::test]
async fn test_combine_with_previous_map_ordered() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();

    let mut stream = stream.combine_with_previous().map_ordered(|stream_item| {
        let item = stream_item;
        Sequenced::new(format!(
            "Previous: {:?}, Current: {}",
            item.previous().map(|p| p.value().to_string()),
            item.current().value()
        ))
    });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut stream, 500).await)).value(),
        "Previous: None, Current: Person[name=Alice, age=25]"
    );

    // Act
    tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut stream, 500).await)).value(),
        String::from(
            "Previous: Some(\"Person[name=Alice, age=25]\"), Current: Person[name=Bob, age=30]"
        )
    );

    // Act
    tx.unbounded_send(Sequenced::new(person_charlie()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut stream, 500).await)).value(),
        String::from(
            "Previous: Some(\"Person[name=Bob, age=30]\"), Current: Person[name=Charlie, age=35]"
        )
    );

    Ok(())
}

#[tokio::test]
async fn test_combine_with_previous_map_ordered_filter_age_change() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();

    let mut stream = stream.combine_with_previous().map_ordered(|stream_item| {
        let item = stream_item;
        let current_age = match item.current().value() {
            TestData::Person(p) => p.age,
            _ => return Sequenced::new(None),
        };
        let previous_age = item.previous().and_then(|prev| match prev.value() {
            TestData::Person(p) => Some(p.age),
            _ => None,
        });

        Sequenced::new(match previous_age {
            Some(prev) if current_age != prev => {
                Some(format!("Age changed from {} to {}", prev, current_age))
            }
            _ => None,
        })
    });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut stream, 500).await)).value(),
        None
    ); // No previous

    // Act
    tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut stream, 500).await)).value(),
        Some(String::from("Age changed from 25 to 30"))
    );

    // Act
    tx.unbounded_send(Sequenced::new(person_charlie()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut stream, 500).await)).value(),
        Some(String::from("Age changed from 30 to 35"))
    );

    Ok(())
}

#[tokio::test]
async fn test_combine_with_previous_map_ordered_to_struct() -> Result<()> {
    // Arrange
    #[derive(Debug, PartialEq, Clone, Ord, PartialOrd, Eq)]
    struct AgeComparison {
        previous_age: Option<u32>,
        current_age: u32,
        age_increased: bool,
    }

    let (tx, stream) = test_channel::<Sequenced<TestData>>();

    let mut stream = stream.combine_with_previous().map_ordered(|stream_item| {
        let item = stream_item;
        let current_age = match item.current().value() {
            TestData::Person(p) => p.age,
            _ => 0,
        };
        let previous_age = item.previous().and_then(|prev| match prev.value() {
            TestData::Person(p) => Some(p.age),
            _ => None,
        });
        let age_increased = previous_age.is_some_and(|prev| current_age > prev);

        Sequenced::new(AgeComparison {
            previous_age,
            current_age,
            age_increased,
        })
    });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut stream, 500).await)).value(),
        AgeComparison {
            previous_age: None,
            current_age: 25,
            age_increased: false,
        }
    );

    // Act
    tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut stream, 500).await)).value(),
        AgeComparison {
            previous_age: Some(25),
            current_age: 30,
            age_increased: true,
        }
    );

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut stream, 500).await)).value(),
        AgeComparison {
            previous_age: Some(30),
            current_age: 25,
            age_increased: false,
        }
    );

    // Act
    tx.unbounded_send(Sequenced::new(person_charlie()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut stream, 500).await)).value(),
        AgeComparison {
            previous_age: Some(25),
            current_age: 35,
            age_increased: true,
        }
    );

    Ok(())
}

#[tokio::test]
async fn test_error_propagation_through_multiple_operators() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result = stream
        .filter_ordered(|x| *x > 1) // Filter out first item
        .combine_with_previous()
        .map_ordered(|x| Sequenced::new(x.current().value() * 10));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 1)))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(2, 2)))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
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
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(4, 4)))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(ref v) if *v.value() == 40
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(5, 5)))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(ref v) if *v.value() == 50
    ));

    drop(tx);

    Ok(())
}

#[tokio::test]
async fn test_filter_ordered_map_ordered() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();

    let mut stream = stream
        .filter_ordered(|test_data| matches!(test_data, TestData::Person(_)))
        .map_ordered(|stream_item| {
            let item = stream_item;
            Sequenced::new(match item.value() {
                TestData::Person(p) => format!("Person: {}", p.name),
                _ => unreachable!(),
            })
        });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut stream, 500).await)).value(),
        "Person: Alice"
    );

    // Act
    tx.unbounded_send(Sequenced::new(animal_dog()))?;

    // Assert
    assert_no_element_emitted(&mut stream, 500).await;

    // Act
    tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut stream, 500).await)).value(),
        "Person: Bob"
    );

    // Act
    tx.unbounded_send(Sequenced::new(plant_rose()))?;

    // Assert
    assert_no_element_emitted(&mut stream, 500).await;

    // Act
    tx.unbounded_send(Sequenced::new(person_charlie()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut stream, 500).await)).value(),
        "Person: Charlie"
    );

    Ok(())
}

#[tokio::test]
async fn test_map_ordered_basic_transformation() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream.combine_with_previous().map_ordered(|stream_item| {
        Sequenced::new(format!(
            "Previous: {:?}, Current: {}",
            stream_item.previous().map(|p| p.value().to_string()),
            stream_item.current().value()
        ))
    });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        "Previous: None, Current: Person[name=Alice, age=25]"
    );

    // Act
    tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        "Previous: Some(\"Person[name=Alice, age=25]\"), Current: Person[name=Bob, age=30]"
    );

    // Act
    tx.unbounded_send(Sequenced::new(person_charlie()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        "Previous: Some(\"Person[name=Bob, age=30]\"), Current: Person[name=Charlie, age=35]"
    );

    Ok(())
}

#[tokio::test]
async fn test_map_ordered_boolean_logic() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream.combine_with_previous().map_ordered(|stream_item| {
        // Returns true if age increased from previous
        let current_age = match stream_item.current().value() {
            TestData::Person(p) => p.age,
            _ => 0,
        };
        Sequenced::new(stream_item.previous().as_ref().is_some_and(|prev| {
            if let TestData::Person(p) = prev.value() {
                current_age > p.age
            } else {
                false
            }
        }))
    });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    assert!(!unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value());

    // Act
    tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    assert!(unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value());

    // Act
    tx.unbounded_send(Sequenced::new(person_charlie()))?;

    // Assert
    assert!(unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value());

    // Act
    tx.unbounded_send(Sequenced::new(person_dave()))?;

    // Assert
    assert!(!unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value());

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    assert!(!unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value());

    Ok(())
}

#[tokio::test]
async fn test_map_ordered_chain_after_error() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();

    // Chain combine_with_previous and map
    let mut result = stream
        .combine_with_previous()
        .map_ordered(|x| Sequenced::new(x.current().value() * 2));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(5, 1)))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(v) if *v.value() == 10
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(15, 3)))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(v) if *v.value() == 30
    ));

    // Act
    drop(tx);

    // Assert
    Ok(())
}

#[tokio::test]
async fn test_map_ordered_empty_stream() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream
        .combine_with_previous()
        .map_ordered(|stream_item| Sequenced::new(stream_item.current().value().to_string()));

    // Act
    drop(tx); // Close the stream

    // Assert
    assert_stream_ended(&mut result, 500).await;

    Ok(())
}

#[tokio::test]
async fn test_map_ordered_extract_age_difference() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream
        .combine_with_previous()
        .map_ordered(|stream_item| -> Sequenced<i32> {
            let current_age = match stream_item.current().value() {
                TestData::Person(p) => p.age as i32,
                _ => 0,
            };
            let previous_age =
                stream_item
                    .previous()
                    .as_ref()
                    .and_then(|prev| match prev.value() {
                        TestData::Person(p) => Some(p.age as i32),
                        _ => None,
                    });
            Sequenced::new(current_age - previous_age.unwrap_or(current_age))
        });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        0
    );

    // Act
    tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        5
    );

    // Act
    tx.unbounded_send(Sequenced::new(person_dave()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        -2
    );

    // Act
    tx.unbounded_send(Sequenced::new(person_charlie()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        7
    );

    Ok(())
}

#[tokio::test]
async fn test_map_ordered_multiple_transformations() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream.combine_with_previous().map_ordered(|stream_item| {
        // First transformation: extract age
        Sequenced::new(match stream_item.current().value() {
            TestData::Person(p) => p.age,
            _ => 0,
        })
    });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        25
    );

    // Act
    tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        30
    );

    // Act
    tx.unbounded_send(Sequenced::new(person_charlie()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        35
    );

    Ok(())
}

#[tokio::test]
async fn test_map_ordered_preserves_error_passthrough() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result = stream
        .combine_with_previous()
        .map_ordered(|x| Sequenced::new(x.current().value() * 100));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ),);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(2, 2)))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(v) if *v.value() == 200
    ));

    drop(tx);

    Ok(())
}

#[tokio::test]
async fn test_map_ordered_preserves_ordering() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream.combine_with_previous().map_ordered(|stream_item| {
        // Extract name from current
        Sequenced::new(match stream_item.current().value() {
            TestData::Person(p) => p.name.clone(),
            _ => String::from("Unknown"),
        })
    });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        "Alice"
    );

    // Act
    tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        "Bob"
    );

    // Act
    tx.unbounded_send(Sequenced::new(person_charlie()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        "Charlie"
    );

    // Act
    tx.unbounded_send(Sequenced::new(person_dave()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        "Dave"
    );

    Ok(())
}

#[tokio::test]
async fn test_map_ordered_propagates_errors() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result = stream
        .combine_with_previous()
        .map_ordered(|x| Sequenced::new(format!("Current: {}", x.current().value())));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(1)))?;

    // Assert
    assert!(
        matches!(unwrap_stream(&mut result, 100).await, StreamItem::Value(ref v) if v.value() == "Current: 1")
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(2)))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(_)
    ));

    drop(tx);

    Ok(())
}

#[tokio::test]
async fn test_map_ordered_single_value() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream
        .combine_with_previous()
        .map_ordered(|stream_item| Sequenced::new(stream_item.current().value().to_string()));

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        "Person[name=Alice, age=25]"
    );

    Ok(())
}

#[tokio::test]
async fn test_map_ordered_to_struct() -> Result<()> {
    // Arrange
    #[derive(Debug, PartialEq, Clone, Ord, PartialOrd, Eq)]
    struct AgeComparison {
        previous_age: Option<u32>,
        current_age: u32,
        age_increased: bool,
    }

    impl AgeComparison {
        fn new(previous_age: Option<u32>, current_age: u32) -> Self {
            let age_increased = previous_age.is_some_and(|prev| current_age > prev);
            AgeComparison {
                previous_age,
                current_age,
                age_increased,
            }
        }
    }

    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream.combine_with_previous().map_ordered(|stream_item| {
        let current_age = match stream_item.current().value() {
            TestData::Person(p) => p.age,
            _ => 0,
        };
        let previous_age = stream_item
            .previous()
            .as_ref()
            .and_then(|prev| match prev.value() {
                TestData::Person(p) => Some(p.age),
                _ => None,
            });
        Sequenced::new(AgeComparison::new(previous_age, current_age))
    });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        AgeComparison::new(None, 25)
    );

    // Act
    tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        AgeComparison::new(Some(25), 30)
    );

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        AgeComparison::new(Some(30), 25)
    );

    // Act
    tx.unbounded_send(Sequenced::new(person_charlie()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        AgeComparison::new(Some(25), 35)
    );

    Ok(())
}

#[tokio::test]
async fn test_map_ordered_transformation_after_error() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();

    // Use combine_with_previous then map
    let mut result = stream
        .combine_with_previous()
        .map_ordered(|x| Sequenced::new(x.current().value() * 2));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 1)))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(v) if *v.value() == 20
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(20, 2)))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(v) if *v.value() == 40
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(40, 4)))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(v) if *v.value() == 80
    ));

    drop(tx);

    Ok(())
}

#[tokio::test]
async fn test_map_ordered_with_complex_closure() -> Result<()> {
    // Arrange
    #[derive(Debug, PartialEq, Clone, Ord, PartialOrd, Eq)]
    struct PersonSummary {
        name: String,
        age_category: &'static str,
        changed_from_previous: bool,
    }

    impl PersonSummary {
        fn new(name: String, age_category: &'static str, changed_from_previous: bool) -> Self {
            PersonSummary {
                name,
                age_category,
                changed_from_previous,
            }
        }
    }

    let (tx, stream) = test_channel::<Sequenced<TestData>>();

    let mut result = stream.combine_with_previous().map_ordered(|stream_item| {
        let current = match stream_item.current().value() {
            TestData::Person(p) => p,
            _ => panic!("Expected person"),
        };

        let age_category = match current.age {
            0..=17 => "child",
            18..=29 => "young adult",
            30..=59 => "adult",
            _ => "senior",
        };

        let changed_from_previous = !stream_item.previous().as_ref().is_some_and(|prev| {
            if let TestData::Person(prev_person) = prev.value() {
                prev_person.name == current.name
            } else {
                false
            }
        });

        Sequenced::new(PersonSummary::new(
            current.name.clone(),
            age_category,
            changed_from_previous,
        ))
    });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        PersonSummary::new(String::from("Alice"), "young adult", true)
    );

    // Act
    tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        PersonSummary::new(String::from("Bob"), "adult", true)
    );

    // Act
    tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        PersonSummary::new(String::from("Bob"), "adult", false)
    );

    Ok(())
}

#[tokio::test]
async fn test_multiple_errors_through_composition() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel_with_errors::<Sequenced<i32>>();
    let (tx2, stream2) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result = stream1
        .combine_latest(vec![stream2], |_| true)
        .combine_with_previous()
        .map_ordered(|x| {
            let state = x.current();
            Sequenced::new(format!("Combined: {:?}", state.values()))
        });

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 1)))?;
    tx2.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 4)))?;

    // Assert
    assert!(
        matches!(unwrap_stream(&mut result, 100).await, StreamItem::Value(ref s) if s.value().contains("Combined"))
    );

    // Act
    tx1.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(3, 3)))?;

    // Assert
    assert!(
        matches!(unwrap_stream(&mut result, 100).await, StreamItem::Value(ref s) if s.value().contains("Combined"))
    );

    // Act
    drop(tx1);
    drop(tx2);

    // Assert
    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_combine_with_previous_map_ordered() -> Result<()> {
    // Arrange
    let (person_tx, person_rx) = test_channel::<Sequenced<TestData>>();
    let (animal_tx, animal_rx) = test_channel::<Sequenced<TestData>>();

    let person_stream = person_rx;
    let animal_stream = animal_rx;

    let stream = person_stream
        .ordered_merge(vec![animal_stream])
        .combine_with_previous()
        .map_ordered(|stream_item| {
            let item = stream_item;
            let curr_str = &item.current().value().to_string();
            let prev_str = item.previous().map(|p| p.value().to_string());
            Sequenced::new(format!("Current: {}, Previous: {:?}", curr_str, prev_str))
        });

    // Act
    person_tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    let mut stream = Box::pin(stream);
    let result = unwrap_value(Some(unwrap_stream(&mut stream, 500).await)).into_inner();
    assert!(result.contains("Alice") && result.contains("Previous: None"));

    // Act
    animal_tx.unbounded_send(Sequenced::new(animal_dog()))?;

    // Assert
    let result = unwrap_value(Some(unwrap_stream(&mut stream, 500).await)).into_inner();
    assert!(result.contains("Dog") && result.contains("Alice"));

    // Act
    person_tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    let result = unwrap_value(Some(unwrap_stream(&mut stream, 500).await)).into_inner();
    assert!(result.contains("Bob") && result.contains("Dog"));

    Ok(())
}

#[tokio::test]
async fn test_scan_ordered_error_propagation_with_map() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();

    let accumulator = |sum: &mut i32, value: &i32| {
        *sum += value;
        *sum
    };

    let mut result = stream
        .scan_ordered(0, accumulator)
        .map_ordered(|sum: Sequenced<i32>| Sequenced::new(sum.into_inner() * 2));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 1)))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(ref v) if *v.value() == 20 // sum=10, doubled=20
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(5, 3)))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(ref v) if *v.value() == 30 // sum=15, doubled=30
    ));

    drop(tx);

    Ok(())
}

#[tokio::test]
async fn test_triple_ordered_merge_combine_with_previous_map_ordered() -> Result<()> {
    // Arrange
    let (person_tx, person_rx) = test_channel::<Sequenced<TestData>>();
    let (animal_tx, animal_rx) = test_channel::<Sequenced<TestData>>();
    let (plant_tx, plant_rx) = test_channel::<Sequenced<TestData>>();

    let person_stream = person_rx;
    let animal_stream = animal_rx;
    let plant_stream = plant_rx;

    let mut stream = person_stream
        .ordered_merge(vec![animal_stream, plant_stream])
        .combine_with_previous()
        .map_ordered(|stream_item| {
            let item = stream_item;
            let variant = match item.current().value() {
                TestData::Person(_) => "Person",
                TestData::Animal(_) => "Animal",
                TestData::Plant(_) => "Plant",
            };
            Sequenced::new(variant.to_string())
        });

    // Act
    person_tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    animal_tx.unbounded_send(Sequenced::new(animal_dog()))?;
    plant_tx.unbounded_send(Sequenced::new(plant_rose()))?;

    let results = [
        unwrap_value(Some(unwrap_stream(&mut stream, 500).await)),
        unwrap_value(Some(unwrap_stream(&mut stream, 500).await)),
        unwrap_value(Some(unwrap_stream(&mut stream, 500).await)),
    ];
    assert!(results.iter().any(|r| r.value() == "Person"));
    assert!(results.iter().any(|r| r.value() == "Animal"));
    assert!(results.iter().any(|r| r.value() == "Plant"));

    Ok(())
}

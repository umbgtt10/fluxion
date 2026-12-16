// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::stream::combine_latest::combine_latest_ext::CombineLatestExt;
use fluxion_rx::stream::distinct_until_changed_by::distinct_until_changed_by_ext::DistinctUntilChangedByExt;
use fluxion_rx::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_test_utils::animal::Animal;
use fluxion_test_utils::helpers::{
    assert_no_element_emitted, assert_stream_ended, test_channel, test_channel_with_errors,
    unwrap_stream, unwrap_value,
};
use fluxion_test_utils::person::Person;
use fluxion_test_utils::sequenced::Sequenced;
use fluxion_test_utils::test_data::{
    animal_dog, animal_spider, person_alice, person_bob, person_charlie, person_dave, person_diane,
    TestData,
};

#[tokio::test]
async fn test_distinct_until_changed_by_alternating() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<i32>>();
    let mut distinct = stream.distinct_until_changed_by(|a, b| a == b);

    // Act
    for i in 0..10 {
        tx.unbounded_send(Sequenced::new(i % 2))?;

        // Assert
        let value = unwrap_stream(&mut distinct, 500)
            .await
            .unwrap()
            .into_inner();
        assert_eq!(value, i % 2);
    }

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_by_alternating_errors_and_values() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut distinct = stream.distinct_until_changed_by(|a, b| match (a, b) {
        (TestData::Person(p1), TestData::Person(p2)) => p1.age == p2.age,
        _ => false,
    });

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_alice())))?;

    let person = unwrap_stream(&mut distinct, 500)
        .await
        .unwrap()
        .into_inner();
    if let TestData::Person(p) = person {
        assert_eq!(p.age, 25);
    } else {
        panic!("Expected Person");
    }

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("E1")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut distinct, 500).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_bob())))?;
    let person = unwrap_stream(&mut distinct, 500)
        .await
        .unwrap()
        .into_inner();
    if let TestData::Person(p) = person {
        assert_eq!(p.age, 30);
    } else {
        panic!("Expected Person");
    }

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("E2")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut distinct, 500).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_charlie())))?;
    let person = unwrap_stream(&mut distinct, 500)
        .await
        .unwrap()
        .into_inner();
    if let TestData::Person(p) = person {
        assert_eq!(p.age, 35);
    } else {
        panic!("Expected Person");
    }

    // Assert
    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_by_case_insensitive() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    // Case-insensitive comparison by name
    let mut distinct = stream.distinct_until_changed_by(|a, b| match (a, b) {
        (TestData::Person(p1), TestData::Person(p2)) => {
            p1.name.to_lowercase() == p2.name.to_lowercase()
        }
        _ => false,
    });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::Person(Person::new(
        "hello".to_string(),
        25,
    ))))?;

    // Assert
    let person = unwrap_stream(&mut distinct, 500)
        .await
        .unwrap()
        .into_inner();
    if let TestData::Person(p) = person {
        assert_eq!(p.name, "hello");
    } else {
        panic!("Expected Person");
    }

    // Act
    tx.unbounded_send(Sequenced::new(TestData::Person(Person::new(
        "HELLO".to_string(),
        25,
    ))))?;
    tx.unbounded_send(Sequenced::new(TestData::Person(Person::new(
        "HeLLo".to_string(),
        25,
    ))))?;

    // Assert
    assert_no_element_emitted(&mut distinct, 100).await;

    // Act
    tx.unbounded_send(Sequenced::new(TestData::Person(Person::new(
        "world".to_string(),
        30,
    ))))?;

    // Assert
    let person = unwrap_stream(&mut distinct, 500)
        .await
        .unwrap()
        .into_inner();
    if let TestData::Person(p) = person {
        assert_eq!(p.name, "world");
    } else {
        panic!("Expected Person");
    }

    // Act
    tx.unbounded_send(Sequenced::new(TestData::Person(Person::new(
        "WORLD".to_string(),
        30,
    ))))?;

    // Assert
    assert_no_element_emitted(&mut distinct, 100).await;

    // Act: Back to previous value with different case - filtered
    tx.unbounded_send(Sequenced::new(TestData::Person(Person::new(
        "World".to_string(),
        30,
    ))))?;

    // Assert
    assert_no_element_emitted(&mut distinct, 100).await;

    // Act: Truly different value
    tx.unbounded_send(Sequenced::new(TestData::Person(Person::new(
        "rust".to_string(),
        35,
    ))))?;

    // Assert
    let person = unwrap_stream(&mut distinct, 500)
        .await
        .unwrap()
        .into_inner();
    if let TestData::Person(p) = person {
        assert_eq!(p.name, "rust");
    } else {
        panic!("Expected Person");
    }

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_by_custom_comparer_with_errors() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut distinct = stream.distinct_until_changed_by(|a, b| match (a, b) {
        (TestData::Person(p1), TestData::Person(p2)) => {
            p1.name.to_lowercase() == p2.name.to_lowercase()
        }
        _ => false,
    });

    // Act & Assert
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::Person(
        Person::new("hello".to_string(), 25),
    ))))?;
    let person = unwrap_stream(&mut distinct, 500)
        .await
        .unwrap()
        .into_inner();
    if let TestData::Person(p) = person {
        assert_eq!(p.name, "hello");
    } else {
        panic!("Expected Person");
    }

    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::Person(
        Person::new("HELLO".to_string(), 25),
    ))))?;
    assert_no_element_emitted(&mut distinct, 100).await;

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;
    assert!(matches!(
        unwrap_stream(&mut distinct, 500).await,
        StreamItem::Error(_)
    ));

    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::Person(
        Person::new("HeLLo".to_string(), 25),
    ))))?;
    assert_no_element_emitted(&mut distinct, 100).await;

    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::Person(
        Person::new("world".to_string(), 30),
    ))))?;
    let person = unwrap_stream(&mut distinct, 500)
        .await
        .unwrap()
        .into_inner();
    if let TestData::Person(p) = person {
        assert_eq!(p.name, "world");
    } else {
        panic!("Expected Person");
    }

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_by_custom_logic() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<i32>>();
    // Consider values "same" if they have the same parity (both even or both odd)
    let mut distinct = stream.distinct_until_changed_by(|a, b| a % 2 == b % 2);

    // Act
    tx.unbounded_send(Sequenced::new(1))?; // Odd

    // Assert
    assert_eq!(
        unwrap_stream(&mut distinct, 500)
            .await
            .unwrap()
            .into_inner(),
        1
    );

    // Act
    tx.unbounded_send(Sequenced::new(3))?;
    tx.unbounded_send(Sequenced::new(5))?;

    // Assert
    assert_no_element_emitted(&mut distinct, 100).await;

    // Act
    tx.unbounded_send(Sequenced::new(2))?;

    // Assert
    assert_eq!(
        unwrap_stream(&mut distinct, 500)
            .await
            .unwrap()
            .into_inner(),
        2
    );

    // Act
    tx.unbounded_send(Sequenced::new(4))?;
    tx.unbounded_send(Sequenced::new(6))?;

    // Assert
    assert_no_element_emitted(&mut distinct, 100).await;

    // Act
    tx.unbounded_send(Sequenced::new(7))?;

    // Assert
    assert_eq!(
        unwrap_stream(&mut distinct, 500)
            .await
            .unwrap()
            .into_inner(),
        7
    );

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_by_empty_stream() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<i32>>();
    let mut distinct = stream.distinct_until_changed_by(|a, b| a == b);

    // Act
    drop(tx);

    // Assert
    assert_stream_ended(&mut distinct, 100).await;

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_by_error_at_start() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut distinct = stream.distinct_until_changed_by(|a, b| match (a, b) {
        (TestData::Person(p1), TestData::Person(p2)) => p1.age == p2.age,
        _ => false,
    });

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Early error")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut distinct, 500).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_alice())))?;

    // Assert
    let person = unwrap_stream(&mut distinct, 500)
        .await
        .unwrap()
        .into_inner();
    if let TestData::Person(p) = person {
        assert_eq!(p.age, 25);
    } else {
        panic!("Expected Person");
    }

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::Person(
        Person::new("Alice Updated".to_string(), 25),
    ))))?;

    // Assert
    assert_no_element_emitted(&mut distinct, 100).await;

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_by_error_between_duplicates() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut distinct = stream.distinct_until_changed_by(|a, b| match (a, b) {
        (TestData::Person(p1), TestData::Person(p2)) => p1.age == p2.age,
        _ => false,
    });

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_alice())))?;

    // Assert
    let person = unwrap_stream(&mut distinct, 500)
        .await
        .unwrap()
        .into_inner();
    if let TestData::Person(p) = person {
        assert_eq!(p.age, 25);
    } else {
        panic!("Expected Person");
    }

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::Person(
        Person::new("Alice Updated".to_string(), 25),
    ))))?;

    // Assert
    assert_no_element_emitted(&mut distinct, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut distinct, 500).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::Person(
        Person::new("Alice v3".to_string(), 25),
    ))))?;

    // Assert
    assert_no_element_emitted(&mut distinct, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_bob())))?;

    // Assert
    let person = unwrap_stream(&mut distinct, 500)
        .await
        .unwrap()
        .into_inner();
    if let TestData::Person(p) = person {
        assert_eq!(p.age, 30);
    } else {
        panic!("Expected Person");
    }

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_by_error_only_stream() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut distinct = stream.distinct_until_changed_by(|a, b| match (a, b) {
        (TestData::Person(p1), TestData::Person(p2)) => p1.age == p2.age,
        _ => false,
    });

    // Act & Assert: Only send errors
    for i in 0..5 {
        tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(format!(
            "Error {}",
            i
        ))))?;
        assert!(matches!(
            unwrap_stream(&mut distinct, 500).await,
            StreamItem::Error(_)
        ));
    }

    drop(tx);

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_by_field_comparison() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();

    let mut distinct = stream.distinct_until_changed_by(|a, b| match (a, b) {
        (TestData::Person(p1), TestData::Person(p2)) => p1.age == p2.age,
        _ => false,
    });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    let person = unwrap_stream(&mut distinct, 500)
        .await
        .unwrap()
        .into_inner();
    if let TestData::Person(p) = person {
        assert_eq!(p.age, 25);
        assert_eq!(p.name, "Alice");
    } else {
        panic!("Expected Person");
    }

    // Act
    tx.unbounded_send(Sequenced::new(TestData::Person(Person::new(
        "Alice Updated".to_string(),
        25,
    ))))?;

    // Assert
    assert_no_element_emitted(&mut distinct, 100).await;

    // Act
    tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    let person = unwrap_stream(&mut distinct, 500)
        .await
        .unwrap()
        .into_inner();
    if let TestData::Person(p) = person {
        assert_eq!(p.age, 30);
    } else {
        panic!("Expected Person");
    }

    // Act
    tx.unbounded_send(Sequenced::new(TestData::Person(Person::new(
        "Bob v2".to_string(),
        30,
    ))))?;

    // Assert
    assert_no_element_emitted(&mut distinct, 100).await;

    // Act
    tx.unbounded_send(Sequenced::new(TestData::Person(Person::new(
        "Alice v3".to_string(),
        25,
    ))))?;

    // Assert
    let person = unwrap_stream(&mut distinct, 500)
        .await
        .unwrap()
        .into_inner();
    if let TestData::Person(p) = person {
        assert_eq!(p.age, 25);
        assert_eq!(p.name, "Alice v3");
    } else {
        panic!("Expected Person");
    }

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_by_many_duplicates() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();

    let mut distinct = stream.distinct_until_changed_by(|a, b| match (a, b) {
        (TestData::Animal(a1), TestData::Animal(a2)) => a1.legs == a2.legs,
        _ => false,
    });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::Animal(Animal::new(
        "Ant".to_string(),
        6,
    ))))?;

    // Assert
    let animal = unwrap_stream(&mut distinct, 500)
        .await
        .unwrap()
        .into_inner();
    if let TestData::Animal(a) = animal {
        assert_eq!(a.legs, 6);
    } else {
        panic!("Expected Animal");
    }

    // Act
    for i in 0..25 {
        tx.unbounded_send(Sequenced::new(TestData::Animal(Animal::new(
            format!("Insect{}", i),
            6,
        ))))?;
    }

    // Assert
    assert_no_element_emitted(&mut distinct, 100).await;

    // Act
    tx.unbounded_send(Sequenced::new(animal_dog()))?;

    // Assert
    let animal = unwrap_stream(&mut distinct, 500)
        .await
        .unwrap()
        .into_inner();
    if let TestData::Animal(a) = animal {
        assert_eq!(a.legs, 4);
    } else {
        panic!("Expected Animal");
    }

    // Act
    for i in 0..10 {
        tx.unbounded_send(Sequenced::new(TestData::Animal(Animal::new(
            format!("Mammal{}", i),
            4,
        ))))?;
    }

    // Assert
    assert_no_element_emitted(&mut distinct, 100).await;

    // Act
    tx.unbounded_send(Sequenced::new(animal_spider()))?;

    // Assert
    let result = unwrap_stream(&mut distinct, 500)
        .await
        .unwrap()
        .into_inner();
    if let TestData::Animal(a) = result {
        assert_eq!(a.legs, 8);
    } else {
        panic!("Expected Animal");
    }

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_by_multiple_errors() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut distinct = stream.distinct_until_changed_by(|a, b| match (a, b) {
        (TestData::Person(p1), TestData::Person(p2)) => p1.age == p2.age,
        _ => false,
    });

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_alice())))?;

    // Assert
    let person = unwrap_stream(&mut distinct, 500)
        .await
        .unwrap()
        .into_inner();
    if let TestData::Person(p) = person {
        assert_eq!(p.age, 25);
    } else {
        panic!("Expected Person");
    }

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 1")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut distinct, 500).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 2")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut distinct, 500).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_bob())))?;

    // Assert
    let person = unwrap_stream(&mut distinct, 500)
        .await
        .unwrap()
        .into_inner();
    if let TestData::Person(p) = person {
        assert_eq!(p.age, 30);
    } else {
        panic!("Expected Person");
    }

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_by_preserves_state_after_error() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut distinct = stream.distinct_until_changed_by(|a, b| match (a, b) {
        (TestData::Person(p1), TestData::Person(p2)) => p1.age == p2.age,
        _ => false,
    });

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_alice())))?;
    let person = unwrap_stream(&mut distinct, 500)
        .await
        .unwrap()
        .into_inner();

    // Assert
    if let TestData::Person(p) = person {
        assert_eq!(p.age, 25);
    } else {
        panic!("Expected Person");
    }

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut distinct, 500).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::Person(
        Person::new("Alice Updated".to_string(), 25),
    ))))?;

    // Assert
    assert_no_element_emitted(&mut distinct, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_bob())))?;

    // Assert
    let person = unwrap_stream(&mut distinct, 500)
        .await
        .unwrap()
        .into_inner();
    if let TestData::Person(p) = person {
        assert_eq!(p.age, 30);
    } else {
        panic!("Expected Person");
    }

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_by_preserves_timestamps() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<i32>>();
    let mut distinct = stream.distinct_until_changed_by(|a, b| a == b);

    // Act
    tx.unbounded_send(Sequenced::with_timestamp(1, 100))?;

    // Assert
    let first = unwrap_stream(&mut distinct, 500).await.unwrap();
    assert_eq!(first.timestamp(), 100);

    // Act
    tx.unbounded_send(Sequenced::with_timestamp(1, 200))?;

    // Assert
    assert_no_element_emitted(&mut distinct, 100).await;

    // Act
    tx.unbounded_send(Sequenced::with_timestamp(2, 300))?;

    // Assert
    let second = unwrap_stream(&mut distinct, 500).await.unwrap();
    assert_eq!(second.timestamp(), 300);
    assert_eq!(second.into_inner(), 2);

    // Act
    tx.unbounded_send(Sequenced::with_timestamp(3, 400))?;

    // Assert
    let third = unwrap_stream(&mut distinct, 500).await.unwrap();
    assert_eq!(third.timestamp(), 400);

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_by_propagates_errors() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut distinct = stream.distinct_until_changed_by(|a, b| match (a, b) {
        (TestData::Person(p1), TestData::Person(p2)) => p1.age == p2.age,
        _ => false,
    });

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::Person(
        Person::new("Alice".to_string(), 25),
    ))))?;

    // Assert
    let person = unwrap_stream(&mut distinct, 500)
        .await
        .unwrap()
        .into_inner();
    if let TestData::Person(p) = person {
        assert_eq!(p.age, 25);
    } else {
        panic!("Expected Person");
    }

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Test error")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut distinct, 500).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_bob())))?;

    // Assert
    let person = unwrap_stream(&mut distinct, 500)
        .await
        .unwrap()
        .into_inner();
    if let TestData::Person(p) = person {
        assert_eq!(p.age, 30);
    } else {
        panic!("Expected Person");
    }

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_by_single_value() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<i32>>();
    let mut distinct = stream.distinct_until_changed_by(|a, b| a == b);

    // Act
    tx.unbounded_send(Sequenced::new(42))?;
    drop(tx);

    // Assert
    assert_eq!(
        unwrap_stream(&mut distinct, 500)
            .await
            .unwrap()
            .into_inner(),
        42
    );
    assert_stream_ended(&mut distinct, 100).await;

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_by_threshold() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    // Only emit if age difference is >= 5 years
    let mut distinct = stream.distinct_until_changed_by(|a, b| match (a, b) {
        (TestData::Person(p1), TestData::Person(p2)) => (p1.age as i32 - p2.age as i32).abs() < 5,
        _ => false,
    });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::Person(Person::new(
        "Alice".to_string(),
        20,
    ))))?;

    // Assert
    let person = unwrap_stream(&mut distinct, 500)
        .await
        .unwrap()
        .into_inner();
    if let TestData::Person(p) = person {
        assert_eq!(p.age, 20);
    } else {
        panic!("Expected Person");
    }

    // Act
    tx.unbounded_send(Sequenced::new(TestData::Person(Person::new(
        "Bob".to_string(),
        22,
    ))))?;
    tx.unbounded_send(Sequenced::new(TestData::Person(Person::new(
        "Carol".to_string(),
        24,
    ))))?;

    // Assert
    assert_no_element_emitted(&mut distinct, 100).await;

    // Act
    tx.unbounded_send(Sequenced::new(person_bob()))?; // Age 30

    // Assert
    let person = unwrap_stream(&mut distinct, 500)
        .await
        .unwrap()
        .into_inner();
    if let TestData::Person(p) = person {
        assert_eq!(p.age, 30);
    } else {
        panic!("Expected Person");
    }

    // Act
    tx.unbounded_send(Sequenced::new(TestData::Person(Person::new(
        "Eve".to_string(),
        33,
    ))))?;

    // Assert
    assert_no_element_emitted(&mut distinct, 100).await;

    // Act
    tx.unbounded_send(Sequenced::new(person_diane()))?; // Age 40

    // Assert
    let person = unwrap_stream(&mut distinct, 500)
        .await
        .unwrap()
        .into_inner();
    if let TestData::Person(p) = person {
        assert_eq!(p.age, 40);
    } else {
        panic!("Expected Person");
    }

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_by_with_combine_latest_composition() -> Result<()> {
    // Arrange
    let (stream1_tx, stream1) = test_channel::<Sequenced<TestData>>();
    let (stream2_tx, stream2) = test_channel::<Sequenced<TestData>>();

    let mut result = stream1
        .combine_latest(vec![stream2], |_| true)
        .map_ordered(|state| {
            let ages: Vec<u32> = state
                .values()
                .iter()
                .map(|td| match td {
                    TestData::Person(p) => p.age,
                    _ => 0,
                })
                .collect();
            let max = *ages.iter().max().unwrap();
            Sequenced::new(max)
        })
        .distinct_until_changed_by(|a, b| (*a as i32 - *b as i32).abs() < 10);

    // Act
    stream1_tx.unbounded_send(Sequenced::new(person_bob()))?;
    stream2_tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        30
    );

    // Act
    stream1_tx.unbounded_send(Sequenced::new(person_charlie()))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_by_with_filter_composition() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();

    let mut result = stream
        .filter_ordered(|test_data| matches!(test_data, TestData::Person(_)))
        .distinct_until_changed_by(|a, b| {
            let age_a = match a {
                TestData::Person(p) => p.age,
                _ => 0,
            };
            let age_b = match b {
                TestData::Person(p) => p.age,
                _ => 0,
            };
            age_a % 2 == age_b % 2
        });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        person_alice()
    );

    // Act
    tx.unbounded_send(Sequenced::new(person_charlie()))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        person_bob()
    );

    // Act
    tx.unbounded_send(Sequenced::new(person_dave()))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    drop(tx);

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_by_with_map_composition() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();

    let mut result = stream
        .map_ordered(|s| {
            let age = match s.value() {
                TestData::Person(p) => p.age,
                _ => 0,
            };
            Sequenced::new(age)
        })
        .distinct_until_changed_by(|a, b| (*a as i32 - *b as i32).abs() < 3);

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        25
    );

    // Act
    tx.unbounded_send(Sequenced::new(person_dave()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        28
    );

    // Act
    tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(Sequenced::new(person_charlie()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        35
    );

    Ok(())
}

#[tokio::test]
async fn test_map_ordered_then_distinct_until_changed_by_propagates_error() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut result = stream
        .map_ordered(|x| x)
        .distinct_until_changed_by(|a, b| match (a, b) {
            (TestData::Person(p1), TestData::Person(p2)) => p1.age == p2.age,
            _ => false,
        });

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_alice())))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Map error")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    Ok(())
}

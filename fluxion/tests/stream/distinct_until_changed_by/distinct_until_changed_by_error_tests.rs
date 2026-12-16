// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::stream::distinct_until_changed_by::distinct_until_changed_by_ext::DistinctUntilChangedByExt;
use fluxion_test_utils::{
    helpers::{assert_no_element_emitted, test_channel_with_errors, unwrap_stream},
    person::Person,
    sequenced::Sequenced,
    test_data::{person_alice, person_bob, person_charlie, TestData},
};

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

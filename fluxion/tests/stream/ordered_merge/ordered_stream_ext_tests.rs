// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::ordered_merge::permutations::{
    assert_every_permutation_merges_in_send_order, Channels, Merged,
};
use anyhow::Result;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::fluxion_subject::FluxionSubject;
use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::into_stream::IntoStream;
use fluxion_core::stream_item::StreamItem;
use fluxion_core::timestamped::Timestamped;
use fluxion_rx::stream::distinct_until_changed_by::distinct_until_changed_by_ext::DistinctUntilChangedByExt;
use fluxion_rx::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::stream::ordered_merge::ordered_stream_ext::OrderedStreamExt;
use fluxion_test_utils::helpers::{test_channel, test_channel_with_errors};
use fluxion_test_utils::sequenced::Sequenced;
use fluxion_test_utils::test_data::TestData;
use fluxion_test_utils::test_stream_ext::TestStreamExt;
use futures::StreamExt;
use tokio::spawn;

#[tokio::test]
async fn subject_ordered_merge_distinct_by_species() -> Result<()> {
    // Arrange
    let plants: FluxionSubject<Sequenced<TestData>> = FluxionSubject::new();
    let (other_tx, other_rx) = test_channel::<Sequenced<TestData>>();

    let mut merged = plants
        .subscribe()
        .unwrap()
        .ordered_merge(vec![other_rx])
        .distinct_until_changed_by(|prev, current| match (prev, current) {
            (TestData::Plant(p1), TestData::Plant(p2)) => p1.species == p2.species,
            _ => false,
        });

    // Act
    plants.send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::plant_rose(),
        1,
    )))?;
    other_tx.unbounded_send(Sequenced::with_timestamp(TestData::plant_rose(), 2))?;
    plants.send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::plant_sunflower(),
        3,
    )))?;

    // Assert
    assert!(
        matches!(merged.unwrap_next(200).await.unwrap().into_inner(), TestData::Plant(ref p) if p.species == "Rose")
    );

    assert!(
        matches!(merged.unwrap_next(200).await.unwrap().into_inner(), TestData::Plant(ref p) if p.species == "Sunflower")
    );
    Ok(())
}

#[tokio::test]
async fn test_filter_then_ordered_merge() -> Result<()> {
    // Arrange
    let (tx1, s1) = test_channel::<Sequenced<TestData>>();
    let (tx2, s2) = test_channel::<Sequenced<TestData>>();

    let filtered1 = s1.filter_ordered(|item| matches!(item, TestData::Animal(_)));
    let filtered2 = s2.filter_ordered(|item| matches!(item, TestData::Animal(_)));

    let mut result = filtered1.ordered_merge(vec![filtered2]);

    // Act
    tx1.unbounded_send(Sequenced::with_timestamp(TestData::person_alice(), 1))?;
    tx2.unbounded_send(Sequenced::with_timestamp(TestData::animal_dog(), 2))?;
    tx1.unbounded_send(Sequenced::with_timestamp(TestData::animal_spider(), 3))?;
    tx2.unbounded_send(Sequenced::with_timestamp(TestData::plant_rose(), 4))?;

    // Assert
    assert!(
        matches!(&result.unwrap_next(200).await.into_inner(), v if v == &TestData::animal_dog())
    );
    assert!(
        matches!(&result.unwrap_next(200).await.into_inner(), v if v == &TestData::animal_spider())
    );

    Ok(())
}

#[tokio::test]
async fn test_filter_then_ordered_merge_with_errors() -> Result<()> {
    // Arrange
    let (tx1, s1) = test_channel_with_errors::<Sequenced<TestData>>();
    let (tx2, s2) = test_channel_with_errors::<Sequenced<TestData>>();

    let filtered1 = s1.into_stream().filter_ordered(|x| match x {
        TestData::Person(p) => p.age > 5,
        TestData::Animal(a) => a.legs > 5,
        _ => false,
    });
    let filtered2 = s2.into_stream().filter_ordered(|x| match x {
        TestData::Person(p) => p.age > 5,
        TestData::Animal(a) => a.legs > 5,
        _ => false,
    });

    let mut result = filtered1.ordered_merge(vec![filtered2]);

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person("P1".to_string(), 3),
        1,
    )))?;
    tx2.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person("P2".to_string(), 7),
        2,
    )))?;
    tx2.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person("P3".to_string(), 2),
        3,
    )))?;
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::animal("A1".to_string(), 8),
        4,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));
    assert!(
        matches!(&result.unwrap_next(100).await, StreamItem::Value(v) if matches!(v.value(), TestData::Person(ref p) if p.age == 7))
    );
    assert!(
        matches!(&result.unwrap_next(100).await, StreamItem::Value(v) if matches!(v.value(), TestData::Animal(ref a) if a.legs == 8))
    );

    Ok(())
}

#[tokio::test]
async fn test_map_then_ordered_merge() -> Result<()> {
    // Arrange
    let (tx1, s1) = test_channel::<Sequenced<TestData>>();
    let (tx2, s2) = test_channel::<Sequenced<TestData>>();

    let mapped1 = s1.map_ordered(|item| {
        let ts = item.timestamp();
        let name = match item.into_inner() {
            TestData::Person(p) => format!("Person: {}", p.name),
            _ => "Other".to_string(),
        };
        Sequenced::with_timestamp(name, ts)
    });
    let mapped2 = s2.map_ordered(|item| {
        let ts = item.timestamp();
        let name = match item.into_inner() {
            TestData::Animal(a) => format!("Animal: {}", a.species),
            _ => "Other".to_string(),
        };
        Sequenced::with_timestamp(name, ts)
    });

    let mut result = mapped1.ordered_merge(vec![mapped2]);

    // Act
    tx1.unbounded_send(Sequenced::with_timestamp(TestData::person_alice(), 1))?;
    tx2.unbounded_send(Sequenced::with_timestamp(TestData::animal_dog(), 2))?;
    tx1.unbounded_send(Sequenced::with_timestamp(TestData::person_bob(), 3))?;

    // Assert
    assert!(
        matches!(&result.unwrap_next(200).await.into_inner(), v if v == &"Person: Alice".to_string())
    );
    assert!(
        matches!(&result.unwrap_next(200).await.into_inner(), v if v == &"Animal: Dog".to_string())
    );
    assert!(
        matches!(&result.unwrap_next(200).await.into_inner(), v if v == &"Person: Bob".to_string())
    );

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_chained_with_errors() -> Result<()> {
    // Arrange
    let (tx1, s1) = test_channel_with_errors::<Sequenced<TestData>>();
    let (tx2, s2) = test_channel_with_errors::<Sequenced<TestData>>();
    let (tx3, s3) = test_channel_with_errors::<Sequenced<TestData>>();

    let merged_12 = s1.ordered_merge(vec![s2]);
    let mut result = merged_12.ordered_merge(vec![s3]);

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person("P1".to_string(), 10),
        1,
    )))?;
    tx2.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 1")))?;
    tx3.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person("P2".to_string(), 20),
        2,
    )))?;
    tx1.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 2")))?;
    tx2.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person("P3".to_string(), 30),
        3,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));
    assert!(
        matches!(&result.unwrap_next(100).await, StreamItem::Value(v) if matches!(v.value(), TestData::Person(ref p) if p.age == 10))
    );
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));
    assert!(
        matches!(&result.unwrap_next(100).await, StreamItem::Value(v) if matches!(v.value(), TestData::Person(ref p) if p.age == 20))
    );
    assert!(
        matches!(&result.unwrap_next(100).await, StreamItem::Value(v) if matches!(v.value(), TestData::Person(ref p) if p.age == 30))
    );

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_consecutive_errors_same_stream() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel_with_errors::<Sequenced<TestData>>();
    let (tx2, stream2) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut merged = stream1.ordered_merge(vec![stream2]);

    // Act
    tx1.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 1")))?;
    tx1.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 2")))?;
    tx2.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::plant_oak(),
        1,
    )))?;

    // Assert
    assert!(matches!(
        merged.unwrap_next(100).await,
        StreamItem::Error(_)
    ));
    assert!(matches!(
        merged.unwrap_next(100).await,
        StreamItem::Error(_)
    ));
    assert!(
        matches!(&merged.unwrap_next(100).await, StreamItem::Value(v) if *v.value() == TestData::plant_oak())
    );

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_continues_after_multiple_errors() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel_with_errors::<Sequenced<i32>>();
    let (tx2, stream2) = test_channel_with_errors::<Sequenced<i32>>();

    let mut merged = stream1.ordered_merge(vec![stream2]);

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 1)))?;
    tx1.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 1")))?;
    tx2.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 2")))?;
    tx2.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(2, 2)))?;
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(3, 3)))?;

    // Assert
    assert!(matches!(
        merged.unwrap_next(100).await,
        StreamItem::Error(_)
    ));
    assert!(matches!(&merged.unwrap_next(100).await, StreamItem::Value(v) if *v.value() == 1));
    assert!(matches!(
        merged.unwrap_next(100).await,
        StreamItem::Error(_)
    ));
    assert!(matches!(&merged.unwrap_next(100).await, StreamItem::Value(v) if *v.value() == 2));
    assert!(matches!(&merged.unwrap_next(100).await, StreamItem::Value(v) if *v.value() == 3));

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_does_not_wait_for_all_streams() -> Result<()> {
    // Arrange
    let (tx1, s1) = test_channel::<Sequenced<TestData>>();
    let (_tx2, s2) = test_channel::<Sequenced<TestData>>();

    let mut merged = s1.ordered_merge(vec![s2]);

    // Act
    tx1.unbounded_send(Sequenced::with_timestamp(TestData::person_alice(), 1))?;

    // Assert
    assert!(
        matches!(&merged.unwrap_next(200).await.into_inner(), v if v == &TestData::person_alice())
    );

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_duplicate_timestamps() -> Result<()> {
    // Arrange
    let (tx1, s1) = test_channel::<Sequenced<TestData>>();
    let (tx2, s2) = test_channel::<Sequenced<TestData>>();

    let mut merged = s1.ordered_merge(vec![s2]);

    // Act
    tx1.unbounded_send(Sequenced::with_timestamp(TestData::person_alice(), 1))?;
    tx2.unbounded_send(Sequenced::with_timestamp(TestData::animal_dog(), 1))?;
    tx1.unbounded_send(Sequenced::with_timestamp(TestData::person_bob(), 2))?;
    tx2.unbounded_send(Sequenced::with_timestamp(TestData::animal_spider(), 2))?;

    // Assert
    let first = merged.unwrap_next(200).await.into_inner();
    let second = merged.unwrap_next(200).await.into_inner();
    let third = merged.unwrap_next(200).await.into_inner();
    let fourth = merged.unwrap_next(200).await.into_inner();

    assert!(first == TestData::person_alice() || first == TestData::animal_dog());
    assert!(second == TestData::person_alice() || second == TestData::animal_dog());
    assert_ne!(first, second);

    assert!(third == TestData::person_bob() || third == TestData::animal_spider());
    assert!(fourth == TestData::person_bob() || fourth == TestData::animal_spider());
    assert_ne!(third, fourth);

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_empty_after_filter() -> Result<()> {
    // Arrange
    let (tx1, s1) = test_channel::<Sequenced<TestData>>();
    let (tx2, s2) = test_channel::<Sequenced<TestData>>();

    let mut result = s1.ordered_merge(vec![s2]).filter_ordered(|x| match x {
        TestData::Person(p) => p.age > 100,
        TestData::Animal(a) => a.legs > 100,
        _ => false,
    });

    // Act
    tx1.unbounded_send(Sequenced::with_timestamp(
        TestData::person("P1".to_string(), 1),
        1,
    ))?;
    tx2.unbounded_send(Sequenced::with_timestamp(
        TestData::person("P2".to_string(), 2),
        2,
    ))?;
    tx1.unbounded_send(Sequenced::with_timestamp(
        TestData::person("P3".to_string(), 3),
        3,
    ))?;

    drop(tx1);
    drop(tx2);

    // Assert
    result.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_empty_streams() -> Result<()> {
    // Arrange
    let (tx1, s1) = test_channel::<Sequenced<TestData>>();
    drop(tx1);
    let (tx2, s2) = test_channel::<Sequenced<TestData>>();
    drop(tx2);

    // Act
    let mut merged = s1.ordered_merge(vec![s2]);

    // Assert
    merged.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_ends_when_all_closed() -> Result<()> {
    // Arrange
    let (tx1, s1) = test_channel::<Sequenced<TestData>>();
    let (tx2, s2) = test_channel::<Sequenced<TestData>>();

    let mut merged = s1.ordered_merge(vec![s2]);

    // Act
    tx1.unbounded_send(Sequenced::with_timestamp(TestData::person_alice(), 1))?;
    tx2.unbounded_send(Sequenced::with_timestamp(TestData::person_bob(), 2))?;

    let _ = merged.unwrap_next(200).await;
    let _ = merged.unwrap_next(200).await;

    drop(tx1);
    drop(tx2);

    // Assert
    merged.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_error_after_filter() -> Result<()> {
    // Arrange
    let (tx1, s1) = test_channel_with_errors::<Sequenced<TestData>>();
    let (tx2, s2) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut result = s1
        .ordered_merge(vec![s2])
        .into_stream()
        .filter_ordered(|x| match x {
            TestData::Person(p) => p.age % 2 == 0,
            TestData::Animal(a) => a.legs % 2 == 0,
            _ => false,
        });

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person("P1".to_string(), 1),
        1,
    )))?;
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person("P2".to_string(), 2),
        2,
    )))?;
    tx2.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;
    tx2.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person("P3".to_string(), 3),
        3,
    )))?;
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person("P4".to_string(), 4),
        4,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));
    assert!(
        matches!(&result.unwrap_next(100).await, StreamItem::Value(v) if matches!(v.value(), TestData::Person(ref p) if p.age == 2))
    );
    assert!(
        matches!(&result.unwrap_next(100).await, StreamItem::Value(v) if matches!(v.value(), TestData::Person(ref p) if p.age == 4))
    );

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_error_at_start() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel_with_errors::<Sequenced<TestData>>();
    let (tx2, stream2) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut merged = stream1.ordered_merge(vec![stream2]);

    // Act
    tx1.unbounded_send(StreamItem::Error(FluxionError::stream_error("Early error")))?;
    tx2.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_dave(),
        1,
    )))?;

    // Assert
    assert!(matches!(
        merged.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    assert!(
        matches!(&merged.unwrap_next(100).await, StreamItem::Value(v) if *v.value() == TestData::person_dave())
    );

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_error_before_stream_ends() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel_with_errors::<Sequenced<TestData>>();
    let (tx2, stream2) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut merged = stream1.ordered_merge(vec![stream2]);

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::animal_bird(),
        1,
    )))?;
    tx1.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(
        matches!(&merged.unwrap_next(100).await, StreamItem::Value(v) if *v.value() == TestData::animal_bird())
    );

    assert!(matches!(
        merged.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    drop(tx1);
    drop(tx2);

    // Assert
    merged.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_error_ordering_by_timestamp() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel_with_errors::<Sequenced<i32>>();
    let (tx2, stream2) = test_channel_with_errors::<Sequenced<i32>>();

    let mut merged = stream1.ordered_merge(vec![stream2]);

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 1)))?;
    tx2.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(2, 2)))?;
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(3, 3)))?;
    tx2.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(4, 4)))?;

    // Assert
    assert!(matches!(&merged.unwrap_next(100).await, StreamItem::Value(v) if *v.value() == 1));
    assert!(matches!(&merged.unwrap_next(100).await, StreamItem::Value(v) if *v.value() == 2));
    assert!(matches!(
        merged.unwrap_next(100).await,
        StreamItem::Error(_)
    ));
    assert!(matches!(&merged.unwrap_next(100).await, StreamItem::Value(v) if *v.value() == 3));
    assert!(matches!(&merged.unwrap_next(100).await, StreamItem::Value(v) if *v.value() == 4));

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_error_preserves_timestamp_through_pipeline() -> Result<()> {
    // Arrange
    let (tx1, s1) = test_channel_with_errors::<Sequenced<TestData>>();
    let (tx2, s2) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut result = s1.ordered_merge(vec![s2]).into_stream().map_ordered(|x| {
        let ts = x.timestamp();
        let doubled = match x.into_inner() {
            TestData::Person(p) => TestData::person(p.name, p.age * 2),
            TestData::Animal(a) => TestData::animal(a.species, a.legs * 2),
            other => other,
        };
        Sequenced::with_timestamp(doubled, ts)
    });

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person("P1".to_string(), 10),
        5,
    )))?;
    tx2.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person("P2".to_string(), 20),
        10,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    let item1 = result.unwrap_next(100).await;
    if let StreamItem::Value(v) = item1 {
        assert_eq!(v.timestamp(), 5);
        if let TestData::Person(p) = v.into_inner() {
            assert_eq!(p.age, 20);
        }
    } else {
        panic!("Expected Value");
    }

    let item2 = result.unwrap_next(100).await;
    if let StreamItem::Value(v) = item2 {
        assert_eq!(v.timestamp(), 10);
        if let TestData::Person(p) = v.into_inner() {
            assert_eq!(p.age, 40);
        }
    } else {
        panic!("Expected Value");
    }

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_errors_only_through_filter() -> Result<()> {
    // Arrange
    let (tx1, s1) = test_channel_with_errors::<Sequenced<TestData>>();
    let (tx2, s2) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut result = s1.ordered_merge(vec![s2]).filter_ordered(|x| match x {
        TestData::Person(p) => p.age > 100,
        TestData::Animal(a) => a.legs > 100,
        _ => false,
    });

    // Act
    tx1.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 1")))?;
    tx2.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 2")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_filter_map_chain() -> Result<()> {
    // Arrange
    let (tx1, s1) = test_channel::<Sequenced<TestData>>();
    let (tx2, s2) = test_channel::<Sequenced<TestData>>();

    let filtered1 = s1.filter_ordered(|x| match x {
        TestData::Person(p) => p.age % 2 == 0,
        TestData::Animal(a) => a.legs % 2 == 0,
        _ => false,
    });
    let filtered2 = s2.filter_ordered(|x| match x {
        TestData::Person(p) => p.age % 2 == 0,
        TestData::Animal(a) => a.legs % 2 == 0,
        _ => false,
    });

    let mut result = filtered1
        .ordered_merge(vec![filtered2])
        .into_stream()
        .map_ordered(|x| {
            let ts = x.timestamp();
            let halved = match x.into_inner() {
                TestData::Person(p) => TestData::person(p.name, p.age / 2),
                TestData::Animal(a) => TestData::animal(a.species, a.legs / 2),
                other => other,
            };
            Sequenced::with_timestamp(halved, ts)
        });

    // Act
    tx1.unbounded_send(Sequenced::with_timestamp(
        TestData::person("P1".to_string(), 1),
        1,
    ))?;
    tx2.unbounded_send(Sequenced::with_timestamp(
        TestData::person("P2".to_string(), 2),
        2,
    ))?;
    tx1.unbounded_send(Sequenced::with_timestamp(
        TestData::animal("A1".to_string(), 4),
        3,
    ))?;
    tx2.unbounded_send(Sequenced::with_timestamp(
        TestData::person("P3".to_string(), 5),
        4,
    ))?;
    tx1.unbounded_send(Sequenced::with_timestamp(
        TestData::person("P4".to_string(), 6),
        5,
    ))?;

    // Assert
    assert!(
        matches!(&result.unwrap_next(200).await.into_inner(), TestData::Person(ref p) if p.age == 1)
    );
    assert!(
        matches!(&result.unwrap_next(200).await.into_inner(), TestData::Animal(ref a) if a.legs == 2)
    );
    assert!(
        matches!(&result.unwrap_next(200).await.into_inner(), TestData::Person(ref p) if p.age == 3)
    );

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_large_volume() -> Result<()> {
    // Arrange
    let (tx1, s1) = test_channel::<Sequenced<i32>>();
    let (tx2, s2) = test_channel::<Sequenced<i32>>();

    let mut merged = s1.ordered_merge(vec![s2]);

    // Act
    for i in 0..1000 {
        tx1.unbounded_send(Sequenced::with_timestamp(i * 2, (i * 2) as u64))?;
        tx2.unbounded_send(Sequenced::with_timestamp(i * 2 + 1, (i * 2 + 1) as u64))?;
    }

    // Assert
    for expected in 0..2000 {
        let item = merged.unwrap_next(200).await;
        assert_eq!(item.into_inner(), expected);
    }

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_map_filter_chain_with_errors() -> Result<()> {
    // Arrange
    let (tx1, s1) = test_channel_with_errors::<Sequenced<TestData>>();
    let (tx2, s2) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut result = s1
        .ordered_merge(vec![s2])
        .map_ordered(|x| {
            let ts = x.timestamp();
            let doubled = match x.into_inner() {
                TestData::Person(p) => TestData::person(p.name, p.age * 2),
                TestData::Animal(a) => TestData::animal(a.species, a.legs * 2),
                other => other,
            };
            Sequenced::with_timestamp(doubled, ts)
        })
        .filter_ordered(|x| match x {
            TestData::Person(p) => p.age > 4,
            TestData::Animal(a) => a.legs > 4,
            _ => false,
        });

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person("P1".to_string(), 1),
        1,
    )))?;
    tx2.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person("P2".to_string(), 3),
        2,
    )))?;
    tx2.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person("P3".to_string(), 2),
        3,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));
    assert!(
        matches!(&result.unwrap_next(100).await, StreamItem::Value(v) if matches!(v.value(), TestData::Person(ref p) if p.age == 6))
    );

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_map_preserves_timestamps() -> Result<()> {
    // Arrange
    let (tx1, s1) = test_channel::<Sequenced<TestData>>();
    let (tx2, s2) = test_channel::<Sequenced<TestData>>();

    let mut result = s1.ordered_merge(vec![s2]).map_ordered(|x| {
        let ts = x.timestamp();
        let doubled = match x.into_inner() {
            TestData::Person(p) => TestData::person(p.name, p.age * 2),
            TestData::Animal(a) => TestData::animal(a.species, a.legs * 2),
            other => other,
        };
        Sequenced::with_timestamp(doubled, ts)
    });

    // Act
    tx1.unbounded_send(Sequenced::with_timestamp(
        TestData::person("P1".to_string(), 10),
        5,
    ))?;
    tx2.unbounded_send(Sequenced::with_timestamp(
        TestData::person("P2".to_string(), 20),
        10,
    ))?;

    // Assert
    let first = result.unwrap_next(200).await;
    assert_eq!(first.timestamp(), 5);
    assert!(matches!(&first.into_inner(), TestData::Person(ref p) if p.age == 20));

    let second = result.unwrap_next(200).await;
    assert_eq!(second.timestamp(), 10);
    assert!(matches!(&second.into_inner(), TestData::Person(ref p) if p.age == 40));

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_mixed_testdata_then_filter() -> Result<()> {
    // Arrange
    let (person_tx, person_stream) = test_channel::<Sequenced<TestData>>();
    let (animal_tx, animal_stream) = test_channel::<Sequenced<TestData>>();

    let mut result = person_stream
        .ordered_merge(vec![animal_stream])
        .filter_ordered(|item| matches!(item, TestData::Person(_)));

    // Act
    person_tx.unbounded_send(Sequenced::with_timestamp(TestData::person_alice(), 1))?;
    animal_tx.unbounded_send(Sequenced::with_timestamp(TestData::animal_dog(), 2))?;
    person_tx.unbounded_send(Sequenced::with_timestamp(TestData::person_bob(), 3))?;
    animal_tx.unbounded_send(Sequenced::with_timestamp(TestData::animal_spider(), 4))?;

    // Assert
    assert!(
        matches!(&result.unwrap_next(200).await.into_inner(), v if v == &TestData::person_alice())
    );
    assert!(
        matches!(&result.unwrap_next(200).await.into_inner(), v if v == &TestData::person_bob())
    );

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_mixed_types_in_enum() -> Result<()> {
    // Arrange
    let (person_tx, person_stream) = test_channel::<Sequenced<TestData>>();
    let (animal_tx, animal_stream) = test_channel::<Sequenced<TestData>>();
    let (plant_tx, plant_stream) = test_channel::<Sequenced<TestData>>();

    let mut merged = person_stream.ordered_merge(vec![animal_stream, plant_stream]);

    // Act
    person_tx.unbounded_send(Sequenced::with_timestamp(TestData::person_alice(), 1))?;
    animal_tx.unbounded_send(Sequenced::with_timestamp(TestData::animal_dog(), 2))?;
    plant_tx.unbounded_send(Sequenced::with_timestamp(TestData::plant_rose(), 3))?;
    person_tx.unbounded_send(Sequenced::with_timestamp(TestData::person_bob(), 4))?;
    animal_tx.unbounded_send(Sequenced::with_timestamp(TestData::animal_bird(), 5))?;
    plant_tx.unbounded_send(Sequenced::with_timestamp(TestData::plant_sunflower(), 6))?;

    // Assert
    assert!(
        matches!(&merged.unwrap_next(200).await.into_inner(), v if v == &TestData::person_alice())
    );
    assert!(
        matches!(&merged.unwrap_next(200).await.into_inner(), v if v == &TestData::animal_dog())
    );
    assert!(
        matches!(&merged.unwrap_next(200).await.into_inner(), v if v == &TestData::plant_rose())
    );
    assert!(
        matches!(&merged.unwrap_next(200).await.into_inner(), v if v == &TestData::person_bob())
    );
    assert!(
        matches!(&merged.unwrap_next(200).await.into_inner(), v if v == &TestData::animal_bird())
    );
    assert!(
        matches!(&merged.unwrap_next(200).await.into_inner(), v if v == &TestData::plant_sunflower())
    );

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_multiple_errors_from_different_streams() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel_with_errors::<Sequenced<TestData>>();
    let (tx2, stream2) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut merged = stream1.ordered_merge(vec![stream2]);

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::plant_rose(),
        1,
    )))?;
    tx2.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 1")))?;
    tx1.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 2")))?;
    tx2.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::animal_spider(),
        4,
    )))?;

    // Assert
    assert!(matches!(
        merged.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    assert!(
        matches!(&merged.unwrap_next(100).await, StreamItem::Value(v) if *v.value() == TestData::plant_rose())
    );

    assert!(matches!(
        merged.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    assert!(
        matches!(&merged.unwrap_next(100).await, StreamItem::Value(v) if *v.value() == TestData::animal_spider())
    );

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_multiple_errors_through_map() -> Result<()> {
    // Arrange
    let (tx1, s1) = test_channel_with_errors::<Sequenced<TestData>>();
    let (tx2, s2) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut result = s1.ordered_merge(vec![s2]).into_stream().map_ordered(|x| {
        let ts = x.timestamp();
        let name = match x.into_inner() {
            TestData::Person(p) => p.name,
            TestData::Animal(a) => a.species,
            TestData::Plant(pl) => pl.species,
        };
        Sequenced::with_timestamp(name, ts)
    });

    // Act
    tx1.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 1")))?;
    tx2.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 2")))?;
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person("P1".to_string(), 10),
        1,
    )))?;
    tx2.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person("P2".to_string(), 20),
        2,
    )))?;
    tx2.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 3")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));
    assert!(matches!(&result.unwrap_next(100).await, StreamItem::Value(v) if v.value() == "P1"));
    assert!(matches!(&result.unwrap_next(100).await, StreamItem::Value(v) if v.value() == "P2"));
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_multiple_streams() -> Result<()> {
    // Arrange
    let (person_tx, person_stream) = test_channel::<Sequenced<TestData>>();
    let (animal_tx, animal_stream) = test_channel::<Sequenced<TestData>>();
    let (plant_tx, plant_stream) = test_channel::<Sequenced<TestData>>();

    let mut merged = person_stream.ordered_merge(vec![animal_stream, plant_stream]);

    // Act
    person_tx.unbounded_send(Sequenced::with_timestamp(TestData::person_alice(), 5))?;
    animal_tx.unbounded_send(Sequenced::with_timestamp(TestData::animal_dog(), 1))?;
    plant_tx.unbounded_send(Sequenced::with_timestamp(TestData::plant_rose(), 3))?;
    animal_tx.unbounded_send(Sequenced::with_timestamp(TestData::animal_spider(), 2))?;
    plant_tx.unbounded_send(Sequenced::with_timestamp(TestData::plant_oak(), 4))?;

    // Assert
    assert!(
        matches!(&merged.unwrap_next(200).await.into_inner(), v if v == &TestData::animal_dog())
    );
    assert_eq!(
        merged.unwrap_next(200).await.into_inner(),
        TestData::animal_spider()
    );
    assert_eq!(
        merged.unwrap_next(200).await.into_inner(),
        TestData::plant_rose()
    );
    assert!(
        matches!(&merged.unwrap_next(200).await.into_inner(), v if v == &TestData::plant_oak())
    );
    assert_eq!(
        merged.unwrap_next(200).await.into_inner(),
        TestData::person_alice()
    );

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_one_stream_closes_early() -> Result<()> {
    // Arrange
    let (tx1, s1) = test_channel::<Sequenced<TestData>>();
    let (tx2, s2) = test_channel::<Sequenced<TestData>>();

    let mut merged = s1.ordered_merge(vec![s2]);

    // Act
    tx1.unbounded_send(Sequenced::with_timestamp(TestData::person_alice(), 1))?;
    tx1.unbounded_send(Sequenced::with_timestamp(TestData::person_bob(), 2))?;
    drop(tx1);

    tx2.unbounded_send(Sequenced::with_timestamp(TestData::animal_dog(), 3))?;
    tx2.unbounded_send(Sequenced::with_timestamp(TestData::animal_spider(), 4))?;

    // Assert
    assert!(
        matches!(&merged.unwrap_next(200).await.into_inner(), v if v == &TestData::person_alice())
    );
    assert!(
        matches!(&merged.unwrap_next(200).await.into_inner(), v if v == &TestData::person_bob())
    );
    assert!(
        matches!(&merged.unwrap_next(200).await.into_inner(), v if v == &TestData::animal_dog())
    );
    assert!(
        matches!(&merged.unwrap_next(200).await.into_inner(), v if v == &TestData::animal_spider())
    );

    drop(tx2);
    merged.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_only_errors_no_values() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel_with_errors::<Sequenced<i32>>();
    let (tx2, stream2) = test_channel_with_errors::<Sequenced<i32>>();

    let mut merged = stream1.ordered_merge(vec![stream2]);

    // Act
    tx1.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 1")))?;
    tx2.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 2")))?;

    // Assert
    assert!(matches!(
        merged.unwrap_next(100).await,
        StreamItem::Error(_)
    ));
    assert!(matches!(
        merged.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_parallel_sends() -> Result<()> {
    // Arrange
    let (tx1, s1) = test_channel::<Sequenced<TestData>>();
    let (tx2, s2) = test_channel::<Sequenced<TestData>>();

    let mut merged = s1.ordered_merge(vec![s2]);

    // Act
    spawn(async move {
        for i in 0..100 {
            tx1.unbounded_send(Sequenced::with_timestamp(
                TestData::person_alice(),
                (i * 2) as u64,
            ))
            .unwrap();
        }
    });

    spawn(async move {
        for i in 0..100 {
            tx2.unbounded_send(Sequenced::with_timestamp(
                TestData::animal_dog(),
                (i * 2 + 1) as u64,
            ))
            .unwrap();
        }
    });

    // Assert
    let mut last_ts = 0;
    for _ in 0..200 {
        let item = merged.unwrap_next(500).await;
        let ts = item.timestamp();
        assert!(ts >= last_ts, "Timestamps must be non-decreasing");
        last_ts = ts;
    }

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_preserves_ordering_through_map() -> Result<()> {
    // Arrange
    let (tx1, s1) = test_channel::<Sequenced<TestData>>();
    let (tx2, s2) = test_channel::<Sequenced<TestData>>();

    let mut result = s1.ordered_merge(vec![s2]).map_ordered(|x| {
        let ts = x.timestamp();
        let name = match x.into_inner() {
            TestData::Person(p) => p.name,
            TestData::Animal(a) => a.species,
            TestData::Plant(pl) => pl.species,
        };
        Sequenced::with_timestamp(name, ts)
    });

    // Act
    tx1.unbounded_send(Sequenced::with_timestamp(
        TestData::person("P3".to_string(), 30),
        3,
    ))?;
    tx2.unbounded_send(Sequenced::with_timestamp(
        TestData::person("P1".to_string(), 10),
        1,
    ))?;
    tx1.unbounded_send(Sequenced::with_timestamp(
        TestData::person("P4".to_string(), 40),
        4,
    ))?;
    tx2.unbounded_send(Sequenced::with_timestamp(
        TestData::person("P2".to_string(), 20),
        2,
    ))?;

    // Assert
    assert!(matches!(&result.unwrap_next(200).await.into_inner(), v if v == "P1"));
    assert!(matches!(&result.unwrap_next(200).await.into_inner(), v if v == "P2"));
    assert!(matches!(&result.unwrap_next(200).await.into_inner(), v if v == "P3"));
    assert!(matches!(&result.unwrap_next(200).await.into_inner(), v if v == "P4"));

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_preserves_timestamp_metadata() -> Result<()> {
    // Arrange
    let (tx1, s1) = test_channel::<Sequenced<TestData>>();
    let (tx2, s2) = test_channel::<Sequenced<TestData>>();

    let mut merged = s1.ordered_merge(vec![s2]);

    // Act
    tx1.unbounded_send(Sequenced::with_timestamp(TestData::person_alice(), 10))?;
    tx2.unbounded_send(Sequenced::with_timestamp(TestData::animal_dog(), 20))?;

    // Assert
    let first = merged.unwrap_next(200).await;
    assert_eq!(first.timestamp(), 10);
    assert_eq!(first.into_inner(), TestData::person_alice());

    let second = merged.unwrap_next(200).await;
    assert_eq!(second.timestamp(), 20);
    assert_eq!(second.into_inner(), TestData::animal_dog());

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_propagates_error_from_first_stream() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel_with_errors::<Sequenced<TestData>>();
    let (tx2, stream2) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut merged = stream1.ordered_merge(vec![stream2]);

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_alice(),
        1,
    )))?;
    tx1.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "Error from stream 1",
    )))?;
    tx2.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::animal_dog(),
        2,
    )))?;

    // Assert
    assert!(
        matches!(&merged.unwrap_next(100).await, StreamItem::Value(v) if *v.value() == TestData::person_alice())
    );

    assert!(matches!(
        merged.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    assert!(
        matches!(&merged.unwrap_next(100).await, StreamItem::Value(v) if *v.value() == TestData::animal_dog())
    );

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_propagates_error_from_second_stream() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel_with_errors::<Sequenced<TestData>>();
    let (tx2, stream2) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut merged = stream1.ordered_merge(vec![stream2]);

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_bob(),
        1,
    )))?;
    tx2.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "Error from stream 2",
    )))?;
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_charlie(),
        3,
    )))?;

    // Assert
    assert!(matches!(
        merged.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    assert!(
        matches!(&merged.unwrap_next(100).await, StreamItem::Value(v) if *v.value() == TestData::person_bob())
    );

    assert!(
        matches!(&merged.unwrap_next(100).await, StreamItem::Value(v) if *v.value() == TestData::person_charlie())
    );

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_then_filter() -> Result<()> {
    // Arrange
    let (tx1, s1) = test_channel::<Sequenced<TestData>>();
    let (tx2, s2) = test_channel::<Sequenced<TestData>>();

    let mut result = s1
        .ordered_merge(vec![s2])
        .filter_ordered(|item| matches!(item, TestData::Person(_)));

    // Act
    tx1.unbounded_send(Sequenced::with_timestamp(TestData::person_alice(), 1))?;
    tx2.unbounded_send(Sequenced::with_timestamp(TestData::animal_dog(), 2))?;
    tx1.unbounded_send(Sequenced::with_timestamp(TestData::person_bob(), 3))?;
    tx2.unbounded_send(Sequenced::with_timestamp(TestData::animal_spider(), 4))?;

    // Assert
    assert!(
        matches!(&result.unwrap_next(200).await.into_inner(), v if v == &TestData::person_alice())
    );
    assert!(
        matches!(&result.unwrap_next(200).await.into_inner(), v if v == &TestData::person_bob())
    );

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_then_filter_with_errors() -> Result<()> {
    // Arrange
    let (tx1, s1) = test_channel_with_errors::<Sequenced<TestData>>();
    let (tx2, s2) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut result = s1
        .ordered_merge(vec![s2])
        .into_stream()
        .filter_ordered(|x| match x {
            TestData::Person(p) => p.age % 2 == 0,
            _ => false,
        });

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person("P1".to_string(), 25),
        1,
    )))?;
    tx2.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 1")))?;
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person("P2".to_string(), 30),
        2,
    )))?;
    tx2.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person("P3".to_string(), 27),
        3,
    )))?;
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person("P4".to_string(), 40),
        4,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));
    assert!(
        matches!(&result.unwrap_next(100).await, StreamItem::Value(v) if matches!(v.value(), TestData::Person(ref p) if p.age == 30))
    );
    assert!(
        matches!(&result.unwrap_next(100).await, StreamItem::Value(v) if matches!(v.value(), TestData::Person(ref p) if p.age == 40))
    );

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_then_map() -> Result<()> {
    // Arrange
    let (tx1, s1) = test_channel::<Sequenced<TestData>>();
    let (tx2, s2) = test_channel::<Sequenced<TestData>>();

    let mut result = s1.ordered_merge(vec![s2]).map_ordered(|item| {
        let ts = item.timestamp();
        let name = match item.into_inner() {
            TestData::Person(p) => p.name,
            TestData::Animal(a) => a.species,
            TestData::Plant(pl) => pl.species,
        };
        Sequenced::with_timestamp(name, ts)
    });

    // Act
    tx1.unbounded_send(Sequenced::with_timestamp(TestData::person_alice(), 1))?;
    tx2.unbounded_send(Sequenced::with_timestamp(TestData::animal_dog(), 2))?;
    tx1.unbounded_send(Sequenced::with_timestamp(TestData::plant_rose(), 3))?;

    // Assert
    assert!(matches!(&result.unwrap_next(200).await.into_inner(), v if v == &"Alice".to_string()));
    assert!(matches!(&result.unwrap_next(200).await.into_inner(), v if v == &"Dog".to_string()));
    assert!(matches!(&result.unwrap_next(200).await.into_inner(), v if v == &"Rose".to_string()));

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_then_map_with_errors() -> Result<()> {
    // Arrange
    let (tx1, s1) = test_channel_with_errors::<Sequenced<TestData>>();
    let (tx2, s2) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut result = s1.ordered_merge(vec![s2]).into_stream().map_ordered(|x| {
        let ts = x.timestamp();
        let doubled = match x.into_inner() {
            TestData::Person(p) => TestData::person(p.name, p.age * 2),
            other => other,
        };
        Sequenced::with_timestamp(doubled, ts)
    });

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person("P1".to_string(), 10),
        1,
    )))?;
    tx2.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person("P2".to_string(), 15),
        2,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));
    assert!(
        matches!(&result.unwrap_next(100).await, StreamItem::Value(v) if matches!(v.value(), TestData::Person(ref p) if p.age == 20))
    );
    assert!(
        matches!(&result.unwrap_next(100).await, StreamItem::Value(v) if matches!(v.value(), TestData::Person(ref p) if p.age == 30))
    );

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_then_ordered_merge() -> Result<()> {
    // Arrange
    let (tx1, s1) = test_channel::<Sequenced<TestData>>();
    let (tx2, s2) = test_channel::<Sequenced<TestData>>();
    let (tx3, s3) = test_channel::<Sequenced<TestData>>();

    let merged_12 = s1.ordered_merge(vec![s2]);

    let mut result = merged_12.ordered_merge(vec![s3]);

    // Act
    tx1.unbounded_send(Sequenced::with_timestamp(TestData::person_alice(), 1))?;
    tx3.unbounded_send(Sequenced::with_timestamp(TestData::plant_rose(), 2))?;
    tx2.unbounded_send(Sequenced::with_timestamp(TestData::animal_dog(), 3))?;
    tx1.unbounded_send(Sequenced::with_timestamp(TestData::person_bob(), 4))?;

    // Assert
    assert!(
        matches!(&result.unwrap_next(200).await.into_inner(), v if v == &TestData::person_alice())
    );
    assert!(
        matches!(&result.unwrap_next(200).await.into_inner(), v if v == &TestData::plant_rose())
    );
    assert!(
        matches!(&result.unwrap_next(200).await.into_inner(), v if v == &TestData::animal_dog())
    );
    assert!(
        matches!(&result.unwrap_next(200).await.into_inner(), v if v == &TestData::person_bob())
    );

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_three_streams_filter_map_errors() -> Result<()> {
    // Arrange
    let (tx1, s1) = test_channel_with_errors::<Sequenced<TestData>>();
    let (tx2, s2) = test_channel_with_errors::<Sequenced<TestData>>();
    let (tx3, s3) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut result = s1
        .ordered_merge(vec![s2, s3])
        .into_stream()
        .filter_ordered(|x| match x {
            TestData::Person(p) => p.age % 2 == 0,
            TestData::Animal(a) => a.legs % 2 == 0,
            _ => false,
        })
        .map_ordered(|x| {
            let ts = x.timestamp();
            let halved = match x.into_inner() {
                TestData::Person(p) => TestData::person(p.name, p.age / 2),
                TestData::Animal(a) => TestData::animal(a.species, a.legs / 2),
                other => other,
            };
            Sequenced::with_timestamp(halved, ts)
        });

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person("P1".to_string(), 2),
        1,
    )))?;
    tx2.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;
    tx3.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person("P2".to_string(), 3),
        2,
    )))?;
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::animal("A1".to_string(), 4),
        3,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));
    assert!(
        matches!(&result.unwrap_next(100).await, StreamItem::Value(v) if matches!(v.value(), TestData::Person(ref p) if p.age == 1))
    );
    assert!(
        matches!(&result.unwrap_next(100).await, StreamItem::Value(v) if matches!(v.value(), TestData::Animal(ref a) if a.legs == 2))
    );

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_three_streams_with_errors() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel_with_errors::<Sequenced<i32>>();
    let (tx2, stream2) = test_channel_with_errors::<Sequenced<i32>>();
    let (tx3, stream3) = test_channel_with_errors::<Sequenced<i32>>();

    let mut merged = stream1.ordered_merge(vec![stream2, stream3]);

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 1)))?;
    tx2.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 1")))?;
    tx3.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(2, 2)))?;
    tx1.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 2")))?;
    tx2.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(3, 3)))?;

    // Assert
    assert!(matches!(
        merged.unwrap_next(100).await,
        StreamItem::Error(_)
    ));
    assert!(matches!(&merged.unwrap_next(100).await, StreamItem::Value(v) if *v.value() == 1));
    assert!(matches!(
        merged.unwrap_next(100).await,
        StreamItem::Error(_)
    ));
    assert!(matches!(&merged.unwrap_next(100).await, StreamItem::Value(v) if *v.value() == 2));
    assert!(matches!(&merged.unwrap_next(100).await, StreamItem::Value(v) if *v.value() == 3));

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_three_streams_with_filter() -> Result<()> {
    // Arrange
    let (tx1, s1) = test_channel::<Sequenced<TestData>>();
    let (tx2, s2) = test_channel::<Sequenced<TestData>>();
    let (tx3, s3) = test_channel::<Sequenced<TestData>>();

    let mut result = s1.ordered_merge(vec![s2, s3]).filter_ordered(|x| match x {
        TestData::Person(p) => p.age % 3 == 0,
        TestData::Animal(a) => a.legs % 3 == 0,
        _ => false,
    });

    // Act
    tx1.unbounded_send(Sequenced::with_timestamp(
        TestData::person("P1".to_string(), 1),
        1,
    ))?;
    tx2.unbounded_send(Sequenced::with_timestamp(
        TestData::person("P2".to_string(), 3),
        2,
    ))?;
    tx3.unbounded_send(Sequenced::with_timestamp(
        TestData::person("P3".to_string(), 5),
        3,
    ))?;
    tx1.unbounded_send(Sequenced::with_timestamp(
        TestData::animal("A1".to_string(), 6),
        4,
    ))?;
    tx2.unbounded_send(Sequenced::with_timestamp(
        TestData::person("P4".to_string(), 7),
        5,
    ))?;
    tx3.unbounded_send(Sequenced::with_timestamp(
        TestData::person("P5".to_string(), 9),
        6,
    ))?;

    // Assert
    assert!(
        matches!(&result.unwrap_next(200).await.into_inner(), TestData::Person(ref p) if p.age == 3)
    );
    assert!(
        matches!(&result.unwrap_next(200).await.into_inner(), TestData::Animal(ref a) if a.legs == 6)
    );
    assert!(
        matches!(&result.unwrap_next(200).await.into_inner(), TestData::Person(ref p) if p.age == 9)
    );

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_timestamp_ordering() -> Result<()> {
    // Arrange
    let (tx1, s1) = test_channel::<Sequenced<TestData>>();
    let (tx2, s2) = test_channel::<Sequenced<TestData>>();

    let mut merged = s1.ordered_merge(vec![s2]);

    // Act
    tx1.unbounded_send(Sequenced::with_timestamp(TestData::person_charlie(), 3))?;
    tx2.unbounded_send(Sequenced::with_timestamp(TestData::person_alice(), 1))?;
    tx1.unbounded_send(Sequenced::with_timestamp(TestData::person_dave(), 4))?;
    tx2.unbounded_send(Sequenced::with_timestamp(TestData::person_bob(), 2))?;

    // Assert
    assert_eq!(
        merged.unwrap_next(200).await.into_inner(),
        TestData::person_alice()
    );
    assert_eq!(
        merged.unwrap_next(200).await.into_inner(),
        TestData::person_bob()
    );
    assert!(
        matches!(&merged.unwrap_next(200).await.into_inner(), v if v == &TestData::person_charlie())
    );
    assert!(
        matches!(&merged.unwrap_next(200).await.into_inner(), v if v == &TestData::person_dave())
    );

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_with_complex_pipeline() -> Result<()> {
    // Arrange
    let (tx1, s1) = test_channel::<Sequenced<TestData>>();
    let (tx2, s2) = test_channel::<Sequenced<TestData>>();

    let mut result = s1
        .ordered_merge(vec![s2])
        .map_ordered(|item| {
            let ts = item.timestamp();
            let val = match item.into_inner() {
                TestData::Person(p) => p.age,
                TestData::Animal(a) => a.legs,
                TestData::Plant(pl) => pl.height,
            };
            Sequenced::with_timestamp(val, ts)
        })
        .filter_ordered(|x| *x > 25);

    // Act
    tx1.unbounded_send(Sequenced::with_timestamp(TestData::person_alice(), 1))?;
    tx2.unbounded_send(Sequenced::with_timestamp(TestData::animal_dog(), 2))?;
    tx1.unbounded_send(Sequenced::with_timestamp(TestData::person_bob(), 3))?;
    tx2.unbounded_send(Sequenced::with_timestamp(TestData::plant_sunflower(), 4))?;

    // Assert
    assert!(matches!(&result.unwrap_next(200).await.into_inner(), v if *v == 30));
    assert!(matches!(&result.unwrap_next(200).await.into_inner(), v if *v == 180));

    Ok(())
}

#[tokio::test]
async fn test_ordered_stream_merge_all_permutations() {
    // Arrange
    let merge: fn(Channels) -> Merged = |streams| {
        let mut items = streams
            .into_iter()
            .map(|stream| stream.map(StreamItem::Value));
        let first = items.next().expect("three channels");
        Box::pin(first.ordered_merge(items.collect()).map(StreamItem::unwrap))
    };

    // Act & Assert
    assert_every_permutation_merges_in_send_order(merge).await;
}

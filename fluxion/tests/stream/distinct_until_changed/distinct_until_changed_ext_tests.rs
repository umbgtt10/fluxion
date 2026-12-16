// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::stream::combine_latest::combine_latest_ext::CombineLatestExt;
use fluxion_rx::stream::combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt;
use fluxion_rx::stream::distinct_until_changed::distinct_until_changed_ext::DistinctUntilChangedExt;
use fluxion_rx::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_test_utils::helpers::{test_channel, test_channel_with_errors, unwrap_value};
use fluxion_test_utils::sequenced::Sequenced;
use fluxion_test_utils::test_data::TestData;
use fluxion_test_utils::test_stream_ext::TestStreamExt;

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
        .distinct_until_changed();

    // Act
    stream1_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    stream2_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        55
    );

    // Act
    stream1_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        60
    );

    // Act
    stream2_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        65
    );

    // Act
    stream1_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        70
    );

    // Act
    stream1_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;
    stream1_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        60
    );

    drop(stream1_tx);
    drop(stream2_tx);

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_alternating() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut distinct = stream.distinct_until_changed();

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        distinct.unwrap_next(500).await.unwrap().into_inner(),
        TestData::person_alice()
    );
    assert_eq!(
        distinct.unwrap_next(500).await.unwrap().into_inner(),
        TestData::person_bob()
    );
    assert_eq!(
        distinct.unwrap_next(500).await.unwrap().into_inner(),
        TestData::person_alice()
    );
    assert_eq!(
        distinct.unwrap_next(500).await.unwrap().into_inner(),
        TestData::person_bob()
    );
    assert_eq!(
        distinct.unwrap_next(500).await.unwrap().into_inner(),
        TestData::person_alice()
    );

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_alternating_errors_and_values() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<bool>>();
    let mut result = stream.distinct_until_changed();

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(true, 1)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(v) if *v.value()
    ));

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("E1")))?;
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(false, 2)))?;
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(v) if !v.value()
    ));

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("E2")))?;
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(false, 3)))?;

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("E3")))?;
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(true, 4)))?;
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(v) if *v.value()
    ));

    drop(tx);
    result.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_basic() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut distinct = stream.distinct_until_changed();

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        distinct.unwrap_next(500).await.unwrap().into_inner(),
        TestData::person_alice()
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    distinct.assert_no_element_emitted(100).await;

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        distinct.unwrap_next(500).await.unwrap().into_inner(),
        TestData::person_bob()
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    distinct.assert_no_element_emitted(100).await;

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    assert_eq!(
        distinct.unwrap_next(500).await.unwrap().into_inner(),
        TestData::person_charlie()
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        distinct.unwrap_next(500).await.unwrap().into_inner(),
        TestData::person_bob()
    );

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_boolean_toggle() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<bool>>();
    let mut distinct = stream.distinct_until_changed();

    // Act
    tx.unbounded_send(Sequenced::new(false))?;

    // Assert
    assert!(!distinct.unwrap_next(500).await.unwrap().into_inner());

    // Act
    tx.unbounded_send(Sequenced::new(false))?;

    // Assert
    distinct.assert_no_element_emitted(100).await;

    // Act
    tx.unbounded_send(Sequenced::new(true))?;

    // Assert
    assert!(distinct.unwrap_next(500).await.unwrap().into_inner());

    // Act
    tx.unbounded_send(Sequenced::new(true))?;
    tx.unbounded_send(Sequenced::new(true))?;

    // Assert
    distinct.assert_no_element_emitted(100).await;

    // Act
    tx.unbounded_send(Sequenced::new(false))?;

    // Assert
    assert!(!distinct.unwrap_next(500).await.unwrap().into_inner());

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_different_types() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut distinct = stream.distinct_until_changed();

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        distinct.unwrap_next(500).await.unwrap().into_inner(),
        TestData::person_alice()
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    distinct.assert_no_element_emitted(100).await;

    // Act
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    assert_eq!(
        distinct.unwrap_next(500).await.unwrap().into_inner(),
        TestData::animal_dog()
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    distinct.assert_no_element_emitted(100).await;

    // Act
    tx.unbounded_send(Sequenced::new(TestData::plant_rose()))?;

    // Assert
    assert_eq!(
        distinct.unwrap_next(500).await.unwrap().into_inner(),
        TestData::plant_rose()
    );

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_empty_stream() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut distinct = stream.distinct_until_changed();

    // Act
    drop(tx);

    // Assert
    distinct.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_error_at_start() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.distinct_until_changed();

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "Initial error",
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_alice(),
        1,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(v) if *v.value() == TestData::person_alice()
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_alice(),
        2,
    )))?;

    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_bob(),
        3,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(v) if *v.value() == TestData::person_bob()
    ));

    // Act
    drop(tx);

    // Assert
    result.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_error_between_duplicates() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.distinct_until_changed();

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_alice(),
        1,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(v) if *v.value() == TestData::person_alice()
    ));

    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_alice(),
        2,
    )))?;

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "Mid-stream error",
    )))?;
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_alice(),
        3,
    )))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_alice(),
        4,
    )))?;

    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_bob(),
        5,
    )))?;
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(v) if *v.value() == TestData::person_bob()
    ));

    drop(tx);
    result.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_error_only_stream() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.distinct_until_changed();

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 1")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 2")))?;
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 3")))?;
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    drop(tx);
    result.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_fresh_timestamps() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut distinct = stream.distinct_until_changed();

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    let first = distinct.unwrap_next(500).await.unwrap();
    let ts1 = first.timestamp();
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    let second = distinct.unwrap_next(500).await.unwrap();
    let ts2 = second.timestamp();

    // Assert
    assert!(
        ts2 > ts1,
        "Expected fresh timestamp on distinct value emission"
    );

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_many_duplicates() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut distinct = stream.distinct_until_changed();

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    for _ in 0..100 {
        tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    }
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        distinct.unwrap_next(500).await.unwrap().into_inner(),
        TestData::person_alice()
    );
    assert_eq!(
        distinct.unwrap_next(500).await.unwrap().into_inner(),
        TestData::person_bob()
    );
    distinct.assert_no_element_emitted(100).await;

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_multiple_errors() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.distinct_until_changed();

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_alice(),
        1,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(v) if *v.value() == TestData::person_alice()
    ));

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 1")))?;
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 2")))?;
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_alice(),
        2,
    )))?;

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 3")))?;
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_bob(),
        3,
    )))?;
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(v) if *v.value() == TestData::person_bob()
    ));

    drop(tx);
    result.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_multiple_errors_in_composition() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result = stream
        .map_ordered(|s| {
            let doubled = s.value() * 2;
            Sequenced::new(doubled)
        })
        .distinct_until_changed();

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 1)))?; // 2

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        2
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 1")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 2")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 4)))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(2, 5)))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        4
    );

    drop(tx);

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_preserves_state_after_error() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.distinct_until_changed();

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_alice(),
        1,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(v) if *v.value() == TestData::person_alice()
    ));

    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_bob(),
        2,
    )))?;
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(v) if *v.value() == TestData::person_bob()
    ));

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_bob(),
        3,
    )))?;

    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_alice(),
        4,
    )))?;
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(v) if *v.value() == TestData::person_alice()
    ));

    drop(tx);
    result.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_propagates_errors() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.distinct_until_changed();

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_alice(),
        1,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(v) if *v.value() == TestData::person_alice()
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Test error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_alice(),
        2,
    )))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_bob(),
        3,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(v) if *v.value() == TestData::person_bob()
    ));

    // Act
    drop(tx);

    // Assert
    result.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_single_value() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut distinct = stream.distinct_until_changed();

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        distinct.unwrap_next(500).await.unwrap().into_inner(),
        TestData::person_alice()
    );

    drop(tx);
    distinct.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_with_combine_with_previous_composition() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();

    let mut result = stream.combine_with_previous().distinct_until_changed();

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(val) if *val.current().value() == TestData::person_alice() && val.previous().is_none()
    ));

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(val) if *val.current().value() == TestData::person_bob() && matches!(&val.previous(), Some(prev) if *prev.value() == TestData::person_alice())
    ));

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(val) if *val.current().value() == TestData::person_charlie() && matches!(&val.previous(), Some(prev) if *prev.value() == TestData::person_bob())
    ));

    drop(tx);

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_with_filter_ordered() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut composed = stream
        .distinct_until_changed()
        .filter_ordered(|data| match data {
            TestData::Person(p) => p.age >= 30,
            _ => true,
        });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?; // age=25, emitted by distinct, filtered by filter_ordered
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?; // Filtered by distinct
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?; // age=30, emitted by both

    // Assert
    assert_eq!(
        composed.unwrap_next(500).await.unwrap().into_inner(),
        TestData::person_bob()
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?; // Filtered by distinct
    composed.assert_no_element_emitted(100).await;

    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?; // age=35, emitted by both

    // Assert
    assert_eq!(
        composed.unwrap_next(500).await.unwrap().into_inner(),
        TestData::person_charlie()
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_dave()))?; // age=28, emitted by distinct, filtered by filter_ordered
    composed.assert_no_element_emitted(100).await;

    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?; // Emitted by both (not a Person)

    // Assert
    assert_eq!(
        composed.unwrap_next(500).await.unwrap().into_inner(),
        TestData::animal_dog()
    );

    Ok(())
}

#[tokio::test]
async fn test_distinct_until_changed_with_map_composition() -> Result<()> {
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
        .distinct_until_changed();

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        25
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        30
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        35
    );

    drop(tx);

    Ok(())
}

#[tokio::test]
async fn test_filter_ordered_distinct_until_changed() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();

    let mut result = stream
        .filter_ordered(|test_data| matches!(test_data, TestData::Person(_)))
        .distinct_until_changed();

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        TestData::person_alice()
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        TestData::person_bob()
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        TestData::person_charlie()
    );

    drop(tx);

    Ok(())
}

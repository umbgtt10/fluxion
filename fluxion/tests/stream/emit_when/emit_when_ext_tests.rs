// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::fluxion_subject::FluxionSubject;
use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::stream::combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt;
use fluxion_rx::stream::combined_state::CombinedState;
use fluxion_rx::stream::emit_when::emit_when_ext::EmitWhenExt;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::stream::ordered_merge::ordered_stream_ext::OrderedStreamExt;
use fluxion_rx::stream::scan_ordered::scan_ordered_ext::ScanOrderedExt;
use fluxion_rx::stream::with_previous::WithPrevious;
use fluxion_test_utils::helpers::{test_channel, test_channel_with_errors, unwrap_value};
use fluxion_test_utils::sequenced::Sequenced;
use fluxion_test_utils::test_data::TestData;
use fluxion_test_utils::test_stream_ext::TestStreamExt;
use futures::StreamExt;

#[tokio::test]
async fn subject_as_filter_for_emit_when() -> Result<()> {
    // Arrange
    let (src_tx, src_rx) = test_channel::<Sequenced<TestData>>();
    let filter_subject: FluxionSubject<Sequenced<TestData>> = FluxionSubject::new();

    let mut stream = src_rx.emit_when(
        filter_subject.subscribe().unwrap(),
        |state| matches!(state.values()[1], TestData::Plant(ref plant) if plant.height >= 100),
    );

    // Act
    src_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    filter_subject.send(StreamItem::Value(Sequenced::new(TestData::plant_rose())))?;
    stream.assert_no_element_emitted(100).await;

    filter_subject.send(StreamItem::Value(Sequenced::new(
        TestData::plant_sunflower(),
    )))?;

    // Assert
    assert!(
        matches!(stream.unwrap_next(200).await.unwrap().into_inner(), TestData::Person(ref person) if person.name == "Alice")
    );

    // Act
    src_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    filter_subject.send(StreamItem::Value(Sequenced::new(TestData::plant_fern())))?;

    // Assert
    assert!(
        matches!(stream.unwrap_next(200).await.unwrap().into_inner(), TestData::Person(ref person) if person.name == "Bob")
    );
    Ok(())
}

#[tokio::test]
async fn test_combine_with_previous_emit_when_map_ordered() -> Result<()> {
    // Arrange
    let (source_tx, source_rx) = test_channel::<Sequenced<TestData>>();
    let (threshold_tx, threshold_rx) = test_channel::<Sequenced<TestData>>();

    let source_stream = source_rx;
    let threshold_stream = threshold_rx;

    let filter_fn = |state: &CombinedState<TestData, u64>| -> bool {
        let values = state.values();
        let current_age = match &values[0] {
            TestData::Person(p) => p.age,
            _ => return false,
        };
        let threshold_age = match &values[1] {
            TestData::Person(p) => p.age,
            _ => return false,
        };
        current_age >= threshold_age
    };

    let mut stream = source_stream
        .combine_with_previous()
        .map_ordered(|wp| wp.current().clone())
        .emit_when(threshold_stream, filter_fn);

    // Act
    threshold_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?; // Threshold 30
    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?; // 25 - below threshold

    // Assert
    stream.assert_no_element_emitted(100).await;

    source_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?; // 35 - above threshold
    let result = unwrap_value(Some(stream.unwrap_next(500).await));

    assert_eq!(*result.value(), TestData::person_charlie());

    Ok(())
}

#[tokio::test]
async fn test_emit_when_alternating_false_conditions() -> Result<()> {
    // Arrange
    // Test alternating between passing and failing conditions
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<i32>>();
    let (filter_tx, filter_stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result =
        source_stream.emit_when(filter_stream, |state| state.values()[0] > state.values()[1]);

    // Act
    // Setup
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 1)))?;
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(5, 2)))?;

    // Assert
    // Should emit (10 > 5)
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(3, 3)))?;
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(20, 4)))?;

    // Assert
    // Should NOT emit 3 (3 > 5 = false), should emit 20 (20 > 5)
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(item) if *item.value() == 20
    ));

    // Act
    drop(source_tx);
    drop(filter_tx);

    // Assert
    Ok(())
}

#[tokio::test]
async fn test_emit_when_both_streams_have_errors() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<i32>>();
    let (filter_tx, filter_stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result =
        source_stream.emit_when(filter_stream, |state| state.values()[0] > state.values()[1]);

    // Act
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(5, 1)))?;
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 2)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    // Error from source
    source_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "Source error",
    )))?;

    let result2 = result.next().await.unwrap();
    assert!(matches!(result2, StreamItem::Error(_)));

    // Error from filter
    filter_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "Filter error",
    )))?;

    let result3 = result.next().await.unwrap();
    assert!(matches!(result3, StreamItem::Error(_)));

    drop(source_tx);
    drop(filter_tx);

    Ok(())
}

#[tokio::test]
async fn test_emit_when_both_values_required() -> Result<()> {
    // Arrange This test highlights that emit_when needs BOTH values
    let (source_tx, source_stream) = test_channel();
    let (filter_tx, filter_stream) = test_channel();

    let filter_fn = |state: &CombinedState<TestData>| -> bool {
        // Only emit when both are present and satisfy condition
        let values = state.values();
        matches!(&values[0], TestData::Person(_)) && matches!(&values[1], TestData::Animal(_))
    };

    let mut result = source_stream.emit_when(filter_stream, filter_fn);

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert: Nothing emitted yet (no filter value)
    result.assert_no_element_emitted(100).await;

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    let emitted_item = unwrap_value(Some(result.unwrap_next(500).await));
    assert_eq!(
        emitted_item.value(),
        &TestData::person_alice(),
        "Expected Alice to be emitted after both values are present"
    );
    Ok(())
}

#[tokio::test]
async fn test_emit_when_complex_multi_condition() -> Result<()> {
    // Arrange Complex business logic - emit when:
    // - Source is a Person with even age
    // - Filter is an Animal with legs > 2
    // - Person age is divisible by animal legs
    let (source_tx, source_stream) = test_channel();
    let (filter_tx, filter_stream) = test_channel();

    let filter_fn = |state: &CombinedState<TestData>| -> bool {
        let values = state.values();
        let source_age = match &values[0] {
            TestData::Person(p) => p.age,
            _ => return false,
        };
        let filter_legs = match &values[1] {
            TestData::Animal(a) => a.legs,
            _ => return false,
        };

        // All conditions must be true
        source_age % 2 == 0 && filter_legs > 2 && source_age % filter_legs == 0
    };

    let mut result = source_stream.emit_when(filter_stream, filter_fn);

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_diane()))?;
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    let emitted_item = unwrap_value(Some(result.unwrap_next(500).await));
    assert_eq!(emitted_item.value(), &TestData::person_diane());

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_ant()))?;

    // Assert
    let emitted_item = unwrap_value(Some(result.unwrap_next(500).await));
    assert_eq!(emitted_item.value(), &TestData::person_bob());

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    Ok(())
}

#[tokio::test]
async fn test_emit_when_cross_type_comparison() -> Result<()> {
    // Arrange Emit when person age equals animal legs (silly but valid comparison)
    let (source_tx, source_stream) = test_channel();
    let (filter_tx, filter_stream) = test_channel();

    let filter_fn = |state: &CombinedState<TestData>| -> bool {
        let values = state.values();
        let source_legs = match &values[0] {
            TestData::Animal(a) => a.legs,
            _ => return false,
        };
        let filter_age = match &values[1] {
            TestData::Person(p) => p.age,
            _ => return false,
        };
        source_legs == filter_age
    };

    let mut result = source_stream.emit_when(filter_stream, filter_fn);

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    filter_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::animal_spider()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::animal_ant()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    Ok(())
}

#[tokio::test]
async fn test_emit_when_delta_based_filtering() -> Result<()> {
    // Arrange Emit when absolute difference between ages > 10
    let (source_tx, source_stream) = test_channel();
    let (filter_tx, filter_stream) = test_channel();

    let filter_fn = |state: &CombinedState<TestData>| -> bool {
        let values = state.values();
        let source_age = match &values[0] {
            TestData::Person(p) => p.age,
            _ => return false,
        };
        let filter_age = match &values[1] {
            TestData::Person(p) => p.age,
            _ => return false,
        };
        source_age.abs_diff(filter_age) > 10
    };

    let mut result = source_stream.emit_when(filter_stream, filter_fn);

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    filter_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_diane()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    let emitted_item = unwrap_value(Some(result.unwrap_next(500).await));
    assert_eq!(
        emitted_item.value(),
        &TestData::person_diane(),
        "Expected Diane to be emitted when age difference > 10"
    );

    Ok(())
}

#[tokio::test]
async fn test_emit_when_empty_streams() -> Result<()> {
    // Arrange
    let filter_fn = |_: &CombinedState<TestData>| -> bool { true };

    // Act
    let (source_tx, source_stream) = test_channel::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel::<Sequenced<TestData>>();
    drop(source_tx);
    drop(filter_tx);

    let mut result = source_stream.emit_when(filter_stream, filter_fn);

    // Assert
    result.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_emit_when_error_before_filter_ready() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<i32>>();
    let (filter_tx, filter_stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result =
        source_stream.emit_when(filter_stream, |state| state.values()[0] > state.values()[1]);

    // Act
    source_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Early error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Continue
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(5, 2)))?;
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 1)))?;
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    drop(source_tx);
    drop(filter_tx);

    Ok(())
}

#[tokio::test]
async fn test_emit_when_filter_compares_source_and_filter() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel();
    let (filter_tx, filter_stream) = test_channel();

    let filter_fn = |state: &CombinedState<TestData>| -> bool {
        let values = state.values();
        let source_age = match &values[0] {
            TestData::Person(p) => p.age,
            _ => return false,
        };
        let filter_legs = match &values[1] {
            TestData::Animal(a) => a.legs,
            _ => return false,
        };
        source_age > filter_legs
    };

    let mut result = source_stream.emit_when(filter_stream, filter_fn);

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    let emitted_item = unwrap_value(Some(result.unwrap_next(500).await));
    assert_eq!(
        emitted_item.value(),
        &TestData::person_alice(),
        "Expected Alice to be emitted when age > legs"
    );

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_spider()))?;

    // Assert
    let emitted_item = unwrap_value(Some(result.unwrap_next(500).await));
    assert_eq!(
        emitted_item.value(),
        &TestData::person_alice(),
        "Expected Alice to be emitted when age > legs (spider)"
    );

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_ant()))?;

    // Assert
    let emitted_item = unwrap_value(Some(result.unwrap_next(500).await));
    assert_eq!(
        emitted_item.value(),
        &TestData::person_alice(),
        "Expected Alice to be emitted when age > legs (ant)"
    );

    Ok(())
}

#[tokio::test]
#[should_panic(expected = "Filter function must not panic!")]
async fn test_emit_when_filter_panics() {
    // Arrange
    let (source_tx, source_stream) = test_channel();
    let (filter_tx, filter_stream) = test_channel();

    let filter_fn =
        |_: &CombinedState<TestData>| -> bool { panic!("Filter function must not panic!") };

    let mut result = source_stream.emit_when(filter_stream, filter_fn);

    // Act
    source_tx
        .unbounded_send(Sequenced::new(TestData::person_alice()))
        .unwrap();
    filter_tx
        .unbounded_send(Sequenced::new(TestData::animal_dog()))
        .unwrap();

    // Assert: Should panic when filter is evaluated
    let _ = result.unwrap_next(100).await;
}

#[tokio::test]
async fn test_emit_when_filter_returns_false_on_filter_update() -> Result<()> {
    // Arrange
    // This tests the branch where filter updates causing condition to become false
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<i32>>();
    let (filter_tx, filter_stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result =
        source_stream.emit_when(filter_stream, |state| state.values()[0] > state.values()[1]);

    // Act
    // Setup initial state: source=10, filter=5 (passes)
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 1)))?;
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(5, 2)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    // Act
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(20, 3)))?;

    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(8, 4)))?;

    // Assert
    // Should emit
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    // Act
    drop(source_tx);
    drop(filter_tx);

    // Assert
    Ok(())
}

#[tokio::test]
async fn test_emit_when_filter_returns_false_on_source_update() -> Result<()> {
    // Arrange
    // This tests the branch where source updates but filter condition is false
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<i32>>();
    let (filter_tx, filter_stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result =
        source_stream.emit_when(filter_stream, |state| state.values()[0] > state.values()[1]);

    // Act
    // Setup: filter value
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(50, 1)))?;

    // Source value less than filter - should NOT emit
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 2)))?;

    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(100, 3)))?;

    // Assert
    // Only this should emit
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    // Act
    drop(source_tx);
    drop(filter_tx);

    // Assert
    Ok(())
}

#[tokio::test]
async fn test_emit_when_filter_stream_closes() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel();
    let (filter_tx, filter_stream) = test_channel();

    let filter_fn = |state: &CombinedState<TestData>| -> bool {
        let values = state.values();
        matches!(&values[0], TestData::Person(_)) && matches!(&values[1], TestData::Animal(_))
    };

    let mut result = source_stream.emit_when(filter_stream, filter_fn);

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    let emitted_item = unwrap_value(Some(result.unwrap_next(500).await));

    // Assert
    assert_eq!(emitted_item.value(), &TestData::person_alice());

    // Act
    drop(filter_tx);

    source_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    let emitted_item = unwrap_value(Some(result.unwrap_next(500).await));

    // Assert
    assert_eq!(
        emitted_item.value(),
        &TestData::person_bob(),
        "Expected source updates to continue after filter stream closes"
    );

    Ok(())
}

#[tokio::test]
async fn test_emit_when_filter_stream_updates_trigger_reevaluation() -> Result<()> {
    // Arrange Emit when source age >= filter legs * 10
    let (source_tx, source_stream) = test_channel();
    let (filter_tx, filter_stream) = test_channel();

    let filter_fn = |state: &CombinedState<TestData>| -> bool {
        let values = state.values();
        let source_age = match &values[0] {
            TestData::Person(p) => p.age,
            _ => return false,
        };
        let filter_legs = match &values[1] {
            TestData::Animal(a) => a.legs,
            _ => return false,
        };
        source_age >= filter_legs * 10
    };

    let mut result = source_stream.emit_when(filter_stream, filter_fn);

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_bird()))?;

    // Assert
    let emitted_item = unwrap_value(Some(result.unwrap_next(500).await));
    assert_eq!(emitted_item.value(), &TestData::person_alice());

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_bird()))?;

    // Assert
    let emitted_item = unwrap_value(Some(result.unwrap_next(500).await));
    assert_eq!(emitted_item.value(), &TestData::person_alice());

    Ok(())
}

#[tokio::test]
async fn test_emit_when_multiple_filter_updates_no_source() -> Result<()> {
    // Arrange
    // Test multiple filter updates before source emits
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<i32>>();
    let (filter_tx, filter_stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result =
        source_stream.emit_when(filter_stream, |state| state.values()[0] > state.values()[1]);

    // Act
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(5, 1)))?;
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 2)))?;
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(3, 3)))?;

    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(15, 4)))?;

    // Assert
    // Should emit (15 > 3)
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    // Act
    drop(source_tx);
    drop(filter_tx);

    // Assert
    Ok(())
}

#[tokio::test]
async fn test_emit_when_multiple_source_updates_with_comparison() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel();
    let (filter_tx, filter_stream) = test_channel();

    let filter_fn = |state: &CombinedState<TestData>| -> bool {
        let values = state.values();
        let source_age = match &values[0] {
            TestData::Person(p) => p.age,
            _ => return false,
        };
        let filter_legs = match &values[1] {
            TestData::Animal(a) => a.legs,
            _ => return false,
        };
        source_age % 2 == 0 && source_age > filter_legs
    };

    let mut result = source_stream.emit_when(filter_stream, filter_fn);

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    let emitted_item = unwrap_value(Some(result.unwrap_next(500).await));

    // Assert
    assert_eq!(
        emitted_item.value(),
        &TestData::person_bob(),
        "Expected Bob (30, even) to be emitted"
    );

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_dave()))?;

    let emitted_item = unwrap_value(Some(result.unwrap_next(500).await));

    // Assert
    assert_eq!(
        emitted_item.value(),
        &TestData::person_dave(),
        "Expected Dave (28, even) to be emitted"
    );

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    Ok(())
}

#[tokio::test]
async fn test_emit_when_name_length_comparison() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel();
    let (filter_tx, filter_stream) = test_channel();

    let filter_fn = |state: &CombinedState<TestData>| -> bool {
        let values = state.values();
        let source_name = match &values[0] {
            TestData::Person(p) => &p.name,
            _ => return false,
        };
        let filter_name = match &values[1] {
            TestData::Animal(a) => &a.species,
            _ => return false,
        };
        source_name.len() > filter_name.len()
    };

    let mut result = source_stream.emit_when(filter_stream, filter_fn);

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    let emitted_item = unwrap_value(Some(result.unwrap_next(500).await));
    assert_eq!(
        emitted_item.value(),
        &TestData::person_charlie(),
        "Expected Charlie to be emitted when name longer than Dog"
    );

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    Ok(())
}

#[tokio::test]
async fn test_emit_when_predicate_continues_after_error() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<i32>>();
    let (filter_tx, filter_stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result =
        source_stream.emit_when(filter_stream, |state| state.values()[0] > state.values()[1]);

    // Act
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(15, 1)))?;

    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 2)))?;

    source_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(25, 4)))?;
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(30, 5)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    // Act
    drop(source_tx);
    drop(filter_tx);

    // Assert
    Ok(())
}

#[tokio::test]
async fn test_emit_when_propagates_error_from_mapped_trigger() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let (trigger_tx, trigger_stream) = test_channel_with_errors::<Sequenced<TestData>>();

    let mapped_trigger = trigger_stream.map_ordered(|x| {
        if let TestData::Animal(a) = x.value() {
            Sequenced::with_timestamp(
                TestData::animal(a.species.clone(), a.legs * 2),
                x.timestamp(),
            )
        } else {
            x.clone()
        }
    });

    let mut result =
        source_stream.emit_when(mapped_trigger, |state: &CombinedState<TestData, u64>| {
            let values = state.values();
            let source_val = &values[0];
            let trigger_val = &values[1];

            match (source_val, trigger_val) {
                (TestData::Person(p), TestData::Animal(a)) => p.age > a.legs,
                _ => false,
            }
        });

    // Act
    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::animal_dog(),
        1,
    )))?;
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_alice(),
        2,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(v) if matches!(v.value(), TestData::Person(p) if p.name == "Alice")
    ));

    // Act
    trigger_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "Trigger Error",
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(e) if e.to_string().contains("Trigger Error")
    ));

    // Act
    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::animal_spider(),
        4,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(v) if matches!(v.value(), TestData::Person(p) if p.name == "Alice")
    ));

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_bob(),
        5,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(v) if matches!(v.value(), TestData::Person(p) if p.name == "Bob")
    ));

    Ok(())
}

#[tokio::test]
async fn test_emit_when_propagates_error_from_scanned_source() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let (trigger_tx, trigger_stream) = test_channel_with_errors::<Sequenced<TestData>>();

    let scanned_source = source_stream.scan_ordered(0u32, |acc, x| {
        if let TestData::Person(p) = x {
            *acc += p.age;
        }
        TestData::person("Sum".to_string(), *acc)
    });

    let mut result =
        scanned_source.emit_when(trigger_stream, |state: &CombinedState<TestData, u64>| {
            let values = state.values();
            let source_val = &values[0];
            let trigger_val = &values[1];

            match (source_val, trigger_val) {
                (TestData::Person(p), TestData::Animal(a)) => p.age > (a.legs * 10),
                _ => false,
            }
        });

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_alice(),
        1,
    )))?;
    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::animal_dog(),
        2,
    )))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_bob(),
        3,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(v) if matches!(v.value(), TestData::Person(p) if p.name == "Sum" && p.age == 55)
    ));

    // Act
    source_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "Source Error",
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(e) if e.to_string().contains("Source Error")
    ));

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_charlie(),
        5,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(v) if matches!(v.value(), TestData::Person(p) if p.name == "Sum" && p.age == 90)
    ));

    Ok(())
}

#[tokio::test]
async fn test_emit_when_propagates_filter_error() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<i32>>();
    let (filter_tx, filter_stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result =
        source_stream.emit_when(filter_stream, |state| state.values()[0] > state.values()[1]);

    // Act
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(5, 1)))?;

    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 2)))?;

    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    filter_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "Filter error",
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(15, 4)))?;
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(20, 3)))?;

    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    drop(source_tx);
    drop(filter_tx);

    Ok(())
}

#[tokio::test]
async fn test_emit_when_propagates_source_error() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<i32>>();
    let (filter_tx, filter_stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result =
        source_stream.emit_when(filter_stream, |state| state.values()[0] > state.values()[1]);

    // Act
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(15, 1)))?;

    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 2)))?;

    source_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "Source error",
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(30, 3)))?;
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    drop(source_tx);
    drop(filter_tx);

    Ok(())
}

#[tokio::test]
async fn test_emit_when_source_none_on_filter_update() -> Result<()> {
    // Arrange
    // This tests the branch where filter updates but source hasn't emitted yet
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<i32>>();
    let (filter_tx, filter_stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result =
        source_stream.emit_when(filter_stream, |state| state.values()[0] > state.values()[1]);

    // Act
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(5, 1)))?;

    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 2)))?;

    // Assert
    // Now it should emit
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    // Act
    drop(source_tx);
    drop(filter_tx);

    // Assert
    Ok(())
}

#[tokio::test]
async fn test_emit_when_source_none_on_source_update() -> Result<()> {
    // Arrange
    // This tests an edge case that shouldn't normally occur, but ensures robustness
    // When source updates, it sets source to Some, so this tests the initial state
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<i32>>();
    let (filter_tx, filter_stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result =
        source_stream.emit_when(filter_stream, |state| state.values()[0] > state.values()[1]);

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 1)))?;

    // Now send filter
    filter_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(5, 2)))?;

    // Assert
    // Should emit now
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    // Act
    drop(source_tx);
    drop(filter_tx);

    // Assert
    Ok(())
}

#[tokio::test]
async fn test_emit_when_source_stream_closes_after_filter() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel();
    let (filter_tx, filter_stream) = test_channel();

    let filter_fn = |_: &CombinedState<TestData>| -> bool { true };

    let mut result = source_stream.emit_when(filter_stream, filter_fn);

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    let emitted_item = unwrap_value(Some(result.unwrap_next(500).await));

    // Assert
    assert_eq!(emitted_item.value(), &TestData::person_alice());

    // Act
    drop(source_tx);

    filter_tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;

    let emitted_item = unwrap_value(Some(result.unwrap_next(500).await));

    // Assert
    assert_eq!(
        emitted_item.value(),
        &TestData::person_alice(),
        "Expected filter updates to re-emit latest source after source closes"
    );

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_spider()))?;

    let emitted_item = unwrap_value(Some(result.unwrap_next(500).await));

    // Assert
    assert_eq!(emitted_item.value(), &TestData::person_alice());

    Ok(())
}

#[tokio::test]
async fn test_emit_when_stateful_comparison() -> Result<()> {
    // Arrange
    // This test shows emit_when is useful for "greater than threshold" patterns
    let (source_tx, source_stream) = test_channel();
    let (filter_tx, filter_stream) = test_channel();

    let filter_fn = |state: &CombinedState<TestData>| -> bool {
        let values = state.values();
        let source_age = match &values[0] {
            TestData::Person(p) => p.age,
            _ => return false,
        };
        let threshold_age = match &values[1] {
            TestData::Person(p) => p.age,
            _ => return false,
        };
        source_age > threshold_age
    };

    let mut result = source_stream.emit_when(filter_stream, filter_fn);

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    let emitted_item = unwrap_value(Some(result.unwrap_next(500).await));

    // Assert
    assert_eq!(
        emitted_item.value(),
        &TestData::person_charlie(),
        "Expected Charlie to be emitted when age > threshold"
    );

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_diane()))?;

    let emitted_item = unwrap_value(Some(result.unwrap_next(500).await));

    // Assert
    assert_eq!(
        emitted_item.value(),
        &TestData::person_diane(),
        "Expected Diane to be emitted when age > threshold"
    );

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::person_diane()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    Ok(())
}

#[tokio::test]
async fn test_emit_when_threshold_comparison() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel();
    let (filter_tx, filter_stream) = test_channel();

    let filter_fn = |state: &CombinedState<TestData>| -> bool {
        let values = state.values();
        let source_height = match &values[0] {
            TestData::Plant(p) => p.height,
            _ => return false,
        };
        let filter_height = match &values[1] {
            TestData::Plant(p) => p.height,
            _ => return false,
        };
        source_height.abs_diff(filter_height) > 50
    };

    let mut result = source_stream.emit_when(filter_stream, filter_fn);

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::plant_rose()))?;
    filter_tx.unbounded_send(Sequenced::new(TestData::plant_sunflower()))?;

    // Assert
    let emitted_item = unwrap_value(Some(result.unwrap_next(500).await));
    assert_eq!(
        emitted_item.value(),
        &TestData::plant_rose(),
        "Expected Rose to be emitted when height difference > 50"
    );

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::plant_sunflower()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_combine_with_previous_emit_when() -> Result<()> {
    // Arrange
    let (person1_tx, person1_rx) = test_channel::<Sequenced<TestData>>();
    let (person2_tx, person2_rx) = test_channel::<Sequenced<TestData>>();
    let (threshold_tx, threshold_rx) = test_channel::<Sequenced<TestData>>();

    let person1_stream = person1_rx;
    let person2_stream = person2_rx;
    let threshold_stream = threshold_rx;

    let filter_fn = |state: &CombinedState<TestData>| -> bool {
        let values = state.values();
        // Extract the current person's age - note that emit_when unwraps to Inner type (TestData)
        let current_age = match &values[0] {
            TestData::Person(p) => p.age,
            _ => return false,
        };
        // Extract the threshold age
        let threshold_age = match &values[1] {
            TestData::Person(p) => p.age,
            _ => return false,
        };
        current_age >= threshold_age
    };

    let threshold_mapped =
        threshold_stream.map(|seq| StreamItem::Value(WithPrevious::new(None, seq.unwrap())));

    let mut output_stream = person1_stream
        .ordered_merge(vec![person2_stream])
        .combine_with_previous()
        .emit_when(threshold_mapped, filter_fn);

    // Act
    threshold_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    person1_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    output_stream.assert_no_element_emitted(100).await;

    // Act
    person2_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    let emitted = unwrap_value(Some(output_stream.unwrap_next(500).await));

    // Assert
    assert_eq!(
        emitted.current().value(),
        &TestData::person_charlie(),
        "Expected Charlie (35) to be emitted when >= threshold (30)"
    );

    // Act
    person1_tx.unbounded_send(Sequenced::new(TestData::person_dave()))?;

    // Assert
    output_stream.assert_no_element_emitted(100).await;

    // Act
    person2_tx.unbounded_send(Sequenced::new(TestData::person_diane()))?;

    let emitted = unwrap_value(Some(output_stream.unwrap_next(500).await));

    // Assert
    assert_eq!(
        emitted.current().value(),
        &TestData::person_diane(),
        "Expected Diane (40) to be emitted when >= threshold (30)"
    );

    // Act
    threshold_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    let emitted = unwrap_value(Some(output_stream.unwrap_next(500).await));

    // Assert
    assert_eq!(
        emitted.current().value(),
        &TestData::person_diane(),
        "Expected Diane (40) to be re-emitted when threshold changes to 25"
    );

    // Act
    person1_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    let emitted = unwrap_value(Some(output_stream.unwrap_next(500).await));

    // Assert
    assert_eq!(
        emitted.current().value(),
        &TestData::person_bob(),
        "Expected Bob (30) to be emitted when >= threshold (25)"
    );

    Ok(())
}

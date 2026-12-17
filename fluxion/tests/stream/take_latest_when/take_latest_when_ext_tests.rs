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
use fluxion_rx::stream::combined_state::CombinedState;
use fluxion_rx::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::stream::ordered_merge::ordered_stream_ext::OrderedStreamExt;
use fluxion_rx::stream::scan_ordered::scan_ordered_ext::ScanOrderedExt;
use fluxion_rx::stream::take_latest_when::take_latest_when_ext::TakeLatestWhenExt;
use fluxion_test_utils::helpers::{test_channel, test_channel_with_errors, unwrap_value};
use fluxion_test_utils::sequenced::Sequenced;
use fluxion_test_utils::test_data::TestData;
use fluxion_test_utils::test_stream_ext::TestStreamExt;
use tokio::spawn;

static COMBINE_FILTER: fn(&CombinedState<TestData, u64>) -> bool = |_| true;
static FILTER: fn(&TestData) -> bool = |_| true;

#[tokio::test]
async fn subject_in_middle_gate_error_is_passed_on_and_stream_goes_on() -> Result<()> {
    // Arrange
    // source -> take_latest_when(gate subject) -> assertions
    let (tx, rx) = test_channel::<Sequenced<TestData>>();
    let gate: FluxionSubject<Sequenced<TestData>> = FluxionSubject::new();

    let mut stream = rx.take_latest_when(
        gate.subscribe().unwrap(),
        |data| matches!(data, TestData::Animal(animal) if animal.legs >= 4),
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    gate.send(StreamItem::Value(Sequenced::new(TestData::animal_spider())))?; // initializes gate
    assert!(matches!(
        stream.unwrap_next(200).await.unwrap().into_inner(),
        TestData::Animal(ref a) if a.species == "Dog"
    ));

    gate.send(StreamItem::Error(FluxionError::stream_error("gate boom")))?;

    // Assert
    assert!(matches!(
        stream.unwrap_next(200).await,
        StreamItem::Error(FluxionError::StreamProcessingError { context }) if context == "gate boom"
    ));

    // Act
    gate.send(StreamItem::Value(Sequenced::new(TestData::animal_spider())))?;

    // Assert
    assert!(matches!(
        stream.unwrap_next(200).await.unwrap().into_inner(),
        TestData::Animal(ref a) if a.species == "Dog"
    ));
    Ok(())
}

#[tokio::test]
async fn subject_in_middle_take_latest_when() -> Result<()> {
    // Arrange
    let (src_tx, src_rx) = test_channel::<Sequenced<TestData>>();
    let gate_subject: FluxionSubject<Sequenced<TestData>> = FluxionSubject::new();

    let source = src_rx;
    let gate = gate_subject.subscribe().unwrap();

    let mut stream = source.take_latest_when(
        gate,
        |signal| matches!(signal, TestData::Animal(animal) if animal.legs >= 4),
    );

    // Act
    src_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    gate_subject.send(StreamItem::Value(Sequenced::new(TestData::animal_spider())))?;

    // Assert
    assert!(
        matches!(stream.unwrap_next(200).await.unwrap().into_inner(), TestData::Person(ref person) if person.name == "Alice")
    );

    // Act
    src_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    gate_subject.send(StreamItem::Value(Sequenced::new(TestData::animal_bird())))?;
    stream.assert_no_element_emitted(100).await;

    gate_subject.send(StreamItem::Value(Sequenced::new(TestData::animal_dog())))?;

    // Assert
    assert!(
        matches!(stream.unwrap_next(200).await.unwrap().into_inner(), TestData::Person(ref person) if person.name == "Bob")
    );
    Ok(())
}

#[tokio::test]
async fn test_combine_latest_take_latest_when() -> Result<()> {
    // Arrange
    let (person_tx, person_rx) = test_channel::<Sequenced<TestData>>();
    let (animal_tx, animal_rx) = test_channel::<Sequenced<TestData>>();
    let (trigger_person_tx, trigger_person_rx) = test_channel::<Sequenced<TestData>>();
    let (trigger_animal_tx, trigger_animal_rx) = test_channel::<Sequenced<TestData>>();

    let person_stream = person_rx;
    let animal_stream = animal_rx;
    let trigger_person_stream = trigger_person_rx;
    let trigger_animal_stream = trigger_animal_rx;

    let trigger_combined =
        trigger_person_stream.combine_latest(vec![trigger_animal_stream], COMBINE_FILTER);

    let mut composed = person_stream
        .combine_latest(vec![animal_stream], COMBINE_FILTER)
        .take_latest_when(trigger_combined, |state| state.values().len() >= 2);

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    composed.assert_no_element_emitted(100).await;

    // Act
    trigger_person_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    trigger_animal_tx.unbounded_send(Sequenced::new(TestData::plant_rose()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(composed.unwrap_next(500).await))
            .into_inner()
            .values(),
        [TestData::person_alice(), TestData::animal_dog()]
    );

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;
    trigger_person_tx.unbounded_send(Sequenced::new(TestData::person_dave()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(composed.unwrap_next(500).await))
            .into_inner()
            .values(),
        [TestData::person_charlie(), TestData::animal_dog()]
    );

    Ok(())
}

#[tokio::test]
async fn test_filter_ordered_take_latest_when() -> Result<()> {
    // Arrange
    let (source_tx, source_rx) = test_channel::<Sequenced<TestData>>();
    let (filter_tx, filter_rx) = test_channel::<Sequenced<TestData>>();

    let mut stream = source_rx
        .filter_ordered(|test_data| matches!(test_data, TestData::Person(_)))
        .take_latest_when(filter_rx, FILTER);

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    source_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    source_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    filter_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(stream.unwrap_next(500).await)).value(),
        TestData::person_bob()
    );

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;
    source_tx.unbounded_send(Sequenced::new(TestData::plant_rose()))?;
    filter_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(stream.unwrap_next(500).await)).value(),
        TestData::person_charlie()
    );

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_take_latest_when() -> Result<()> {
    // Arrange
    let (person_tx, person_rx) = test_channel::<Sequenced<TestData>>();
    let (animal_tx, animal_rx) = test_channel::<Sequenced<TestData>>();
    let (filter_tx, filter_rx) = test_channel::<Sequenced<TestData>>();

    let person_stream = person_rx;
    let animal_stream = animal_rx;
    let filter_stream = filter_rx;

    static LATEST_FILTER: fn(&TestData) -> bool = |_| true;

    let mut composed = person_stream
        .ordered_merge(vec![animal_stream])
        .take_latest_when(filter_stream, LATEST_FILTER);

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    filter_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(composed.unwrap_next(500).await)).value(),
        TestData::person_alice()
    );

    // Act
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    filter_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(composed.unwrap_next(500).await)).value(),
        TestData::animal_dog()
    );

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    filter_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(composed.unwrap_next(500).await)).value(),
        TestData::person_bob()
    );

    // Act
    drop(filter_tx);
    person_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    composed.assert_no_element_emitted(100).await;

    Ok(())
}

#[tokio::test]
async fn test_take_latest_when_alternating_filter_conditions() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<i32>>();
    let (trigger_tx, trigger_stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut triggered_stream = source_stream.take_latest_when(trigger_stream, |val| *val > 10);

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(100, 1)))?;
    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(20, 2)))?;

    // Assert
    assert!(matches!(
        triggered_stream.unwrap_next(500).await,
        StreamItem::Value(_)
    ));

    // Act
    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(5, 3)))?;

    // Assert
    triggered_stream.assert_no_element_emitted(100).await;

    // Act
    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(50, 4)))?;

    // Assert
    assert!(matches!(
        triggered_stream.unwrap_next(500).await,
        StreamItem::Value(_)
    ));

    // Act
    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(0, 5)))?;

    // Assert
    triggered_stream.assert_no_element_emitted(100).await;

    Ok(())
}

#[tokio::test]
async fn test_take_latest_when_both_streams_have_errors() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<i32>>();
    let (trigger_tx, trigger_stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut triggered_stream = source_stream.take_latest_when(trigger_stream, |_| true);

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 1)))?;

    // Assert
    triggered_stream.assert_no_element_emitted(500).await;

    // Act
    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 2)))?;

    // Assert
    assert!(matches!(
        triggered_stream.unwrap_next(500).await,
        StreamItem::Value(_)
    ));

    // Act
    source_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "Source error",
    )))?;

    // Assert
    assert!(matches!(
        triggered_stream.unwrap_next(500).await,
        StreamItem::Error(_)
    ));

    // Act
    trigger_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "Trigger error",
    )))?;

    // Assert
    assert!(matches!(
        triggered_stream.unwrap_next(500).await,
        StreamItem::Error(_)
    ));

    Ok(())
}

#[tokio::test]
async fn test_take_latest_when_boundary_empty_string_zero_values() -> Result<()> {
    // Arrange
    let filter_fn: fn(&TestData) -> bool = |_: &TestData| true;

    let (source_tx, source_stream) = test_channel::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel::<Sequenced<TestData>>();

    let mut result = source_stream.take_latest_when(filter_stream, filter_fn);

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person(String::new(), 0)))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::animal(String::new(), 0)))?;

    // Assert
    assert_eq!(
        *result.unwrap_next(500).await.unwrap().value(),
        TestData::person(String::new(), 0)
    );

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    assert_eq!(
        *result.unwrap_next(500).await.unwrap().value(),
        TestData::person_alice()
    );

    Ok(())
}

#[tokio::test]
async fn test_take_latest_when_boundary_maximum_concurrent_streams() -> Result<()> {
    // Arrange
    let filter_fn: fn(&TestData) -> bool = |_: &TestData| true;

    let num_concurrent: u32 = 50;
    let mut handles = Vec::new();

    for i in 0..num_concurrent {
        let handle = spawn(async move {
            let (source_tx, source_stream) = test_channel::<Sequenced<TestData>>();
            let (filter_tx, filter_stream) = test_channel::<Sequenced<TestData>>();
            let mut result = source_stream.take_latest_when(filter_stream, filter_fn);

            // Act
            source_tx
                .unbounded_send(Sequenced::new(TestData::person(format!("Person{i}"), i)))
                .unwrap();
            filter_tx
                .unbounded_send(Sequenced::new(TestData::animal(format!("Animal{i}"), i)))
                .unwrap();

            // Assert
            let item = result.unwrap_next(500).await.unwrap();
            assert_eq!(item.value(), &TestData::person(format!("Person{i}"), i));

            // Act
            source_tx
                .unbounded_send(Sequenced::new(TestData::person_bob()))
                .unwrap();
            filter_tx
                .unbounded_send(Sequenced::new(TestData::animal_cat()))
                .unwrap();

            // Assert
            let result2 = result.unwrap_next(500).await.unwrap();
            assert_eq!(result2.value(), &TestData::person_bob());
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.await?;
    }

    Ok(())
}

#[tokio::test]
async fn test_take_latest_when_buffer_does_not_grow_unbounded() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel::<Sequenced<TestData>>();

    let filter_fn = |filter_val: &TestData| -> bool {
        match filter_val {
            TestData::Animal(animal) => animal.legs > 5,
            _ => false,
        }
    };

    let mut result = source_stream.take_latest_when(filter_stream, filter_fn);

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;
    for i in 0u32..10000u32 {
        source_tx.unbounded_send(Sequenced::new(TestData::person(format!("Person{i}"), i)))?;
    }

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_ant()))?;

    // Assert
    assert_eq!(
        *result.unwrap_next(500).await.unwrap().value(),
        TestData::person(String::from("Person9999"), 9999u32)
    );
    result.assert_no_element_emitted(100).await;

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    for i in 10000u32..20000u32 {
        source_tx.unbounded_send(Sequenced::new(TestData::person(format!("Person{i}"), i)))?;
    }

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_ant()))?;

    // Assert
    assert_eq!(
        *result.unwrap_next(500).await.unwrap().value(),
        TestData::person(String::from("Person19999"), 19999u32)
    );
    result.assert_no_element_emitted(100).await;

    Ok(())
}

#[tokio::test]
async fn test_take_latest_when_complex_chain_with_scan_and_map() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let (trigger_tx, trigger_stream) = test_channel_with_errors::<Sequenced<TestData>>();

    let scanned_source = source_stream.scan_ordered(0u32, |acc, x| {
        if let TestData::Person(p) = x {
            *acc += p.age;
        }
        TestData::person("Sum".to_string(), *acc)
    });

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

    let mut result = scanned_source.take_latest_when(mapped_trigger, |t| {
        if let TestData::Animal(a) = t {
            a.legs > 10
        } else {
            false
        }
    });

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_alice(),
        1,
    )))?;
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_bob(),
        2,
    )))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::animal_dog(),
        3,
    )))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::animal_ant(),
        4,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(v) if matches!(v.value(), TestData::Person(p) if p.name == "Sum" && p.age == 55)
    ));

    // Act
    source_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Scan Error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(e) if e.to_string().contains("Scan Error")
    ));

    // Act
    trigger_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Map Error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(e) if e.to_string().contains("Map Error")
    ));

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_charlie(),
        5,
    )))?;
    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::animal_spider(),
        6,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(v) if matches!(v.value(), TestData::Person(p) if p.name == "Sum" && p.age == 90)
    ));

    Ok(())
}

#[tokio::test]
async fn test_take_latest_when_empty_streams() -> Result<()> {
    // Arrange
    let filter_fn = |_: &TestData| -> bool { true };

    let (source_tx, source_stream) = test_channel::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel::<Sequenced<TestData>>();

    // Act
    drop(source_tx);
    drop(filter_tx);

    let mut result = source_stream.take_latest_when(filter_stream, filter_fn);

    // Assert
    result.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_take_latest_when_error_before_any_trigger() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<i32>>();
    let (trigger_tx, trigger_stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut triggered_stream = source_stream.take_latest_when(trigger_stream, |_| true);

    // Act
    source_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Early error")))?;

    // Assert
    assert!(matches!(
        triggered_stream.unwrap_next(500).await,
        StreamItem::Error(_)
    ));

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(42, 1)))?;
    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 2)))?;

    // Assert
    assert!(matches!(
        triggered_stream.unwrap_next(500).await,
        StreamItem::Value(_)
    ));

    Ok(())
}

#[tokio::test]
async fn test_take_latest_when_filter_not_satisfied_does_not_emit() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel::<Sequenced<TestData>>();

    let filter_fn = |filter_val: &TestData| -> bool {
        match filter_val {
            TestData::Animal(animal) => animal.legs > 5,
            _ => false,
        }
    };

    let mut result = source_stream.take_latest_when(filter_stream, filter_fn);

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    Ok(())
}

#[tokio::test]
#[should_panic(expected = "Filter panicked")]
async fn test_take_latest_when_filter_panics() {
    // Arrange
    let filter_fn = |_: &TestData| -> bool {
        panic!("Filter panicked");
    };

    let (source_tx, source_stream) = test_channel::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel::<Sequenced<TestData>>();
    let mut result = source_stream.take_latest_when(filter_stream, filter_fn);

    // Act
    source_tx
        .unbounded_send(Sequenced::new(TestData::person_alice()))
        .unwrap();
    filter_tx
        .unbounded_send(Sequenced::new(TestData::animal_dog()))
        .unwrap();

    // Assert
    let _ = result.unwrap_next(100).await;
}

#[tokio::test]
async fn test_take_latest_when_filter_predicate_after_error() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<i32>>();
    let (trigger_tx, trigger_stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut triggered_stream = source_stream.take_latest_when(trigger_stream, |t| *t > 50);

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 1)))?;

    // Assert
    triggered_stream.assert_no_element_emitted(500).await;

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(2, 2)))?;

    // Assert
    triggered_stream.assert_no_element_emitted(500).await;

    // Act
    source_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(matches!(
        triggered_stream.unwrap_next(500).await,
        StreamItem::Error(_)
    ));

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(3, 3)))?;
    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(100, 5)))?;

    // Assert
    assert!(matches!(
        triggered_stream.unwrap_next(500).await,
        StreamItem::Value(_)
    ));

    Ok(())
}

#[tokio::test]
async fn test_take_latest_when_filter_returns_false() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<i32>>();
    let (trigger_tx, trigger_stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut triggered_stream = source_stream.take_latest_when(trigger_stream, |val| *val > 50);

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(100, 1)))?;
    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 2)))?;

    // Assert
    triggered_stream.assert_no_element_emitted(100).await;

    // Act
    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(100, 3)))?;

    // Assert
    assert!(matches!(
        triggered_stream.unwrap_next(500).await,
        StreamItem::Value(_)
    ));

    Ok(())
}

#[tokio::test]
async fn test_take_latest_when_filter_satisfied_emits() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel::<Sequenced<TestData>>();

    let filter_fn = |filter_val: &TestData| -> bool {
        match filter_val {
            TestData::Animal(animal) => animal.legs > 5,
            _ => {
                panic!(
                    "Expected the filter stream to emit an Animal value. But it emitted: {filter_val:?} instead!"
                );
            }
        }
    };

    let mut result = source_stream.take_latest_when(filter_stream, filter_fn);

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_ant()))?;

    // Assert
    assert_eq!(
        *result.unwrap_next(500).await.unwrap().value(),
        TestData::person_alice()
    );

    Ok(())
}

#[tokio::test]
async fn test_take_latest_when_filter_stream_closes_no_further_emits() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel::<Sequenced<TestData>>();

    let filter_fn = |filter_val: &TestData| -> bool {
        match filter_val {
            TestData::Animal(animal) => animal.legs > 5,
            _ => false,
        }
    };

    let mut result = source_stream.take_latest_when(filter_stream, filter_fn);

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_ant()))?;

    // Assert
    assert_eq!(
        *result.unwrap_next(500).await.unwrap().value(),
        TestData::person_alice()
    );

    // Act
    drop(filter_tx);
    source_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    Ok(())
}

#[tokio::test]
async fn test_take_latest_when_filter_toggle_emissions() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel::<Sequenced<TestData>>();

    let filter_fn = |filter_val: &TestData| -> bool {
        match filter_val {
            TestData::Animal(animal) => animal.legs > 5,
            _ => panic!(
                "Expected the filter stream to emit an Animal value. But it emitted: {filter_val:?} instead!",
            ),
        }
    };

    let mut result = source_stream.take_latest_when(filter_stream, filter_fn);

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_ant()))?;

    // Assert
    assert_eq!(
        *result.unwrap_next(500).await.unwrap().value(),
        TestData::person_alice()
    );

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;
    source_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_ant()))?;

    // Assert
    assert_eq!(
        *result.unwrap_next(500).await.unwrap().value(),
        TestData::person_bob()
    );

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_ant()))?;

    // Assert
    assert_eq!(
        *result.unwrap_next(500).await.unwrap().value(),
        TestData::person_charlie()
    );

    Ok(())
}

#[tokio::test]
async fn test_take_latest_when_multiple_emissions_filter_not_satisfied() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel::<Sequenced<TestData>>();

    let filter_fn = |filter_val: &TestData| -> bool {
        match filter_val {
            TestData::Animal(animal) => animal.legs > 5,
            _ => panic!(
                "Expected the filter stream to emit an Animal value. But it emitted: {filter_val:?} instead!",
            ),
        }
    };

    let mut result = source_stream.take_latest_when(filter_stream, filter_fn);

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_ant()))?;

    // Assert
    assert_eq!(
        *result.unwrap_next(500).await.unwrap().value(),
        TestData::person_charlie()
    );

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;
    source_tx.unbounded_send(Sequenced::new(TestData::person_dave()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    Ok(())
}

#[tokio::test]
async fn test_take_latest_when_multiple_emissions_filter_satisfied() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel::<Sequenced<TestData>>();

    let filter_fn = |filter_val: &TestData| -> bool {
        match filter_val {
            TestData::Animal(animal) => animal.legs > 5,
            _ => panic!(
                "Expected the filter stream to emit an Animal value. But it emitted: {filter_val:?} instead!",
            ),
        }
    };

    let mut result = source_stream.take_latest_when(filter_stream, filter_fn);

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_ant()))?;

    // Assert
    let first_item = result.unwrap_next(500).await.unwrap();
    assert_eq!(*first_item.value(), TestData::person_alice());

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_ant()))?;

    // Assert
    assert_eq!(
        *result.unwrap_next(500).await.unwrap().value(),
        TestData::person_bob()
    );

    Ok(())
}

#[tokio::test]
async fn test_take_latest_when_multiple_source_updates_while_filter_false() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel::<Sequenced<TestData>>();

    let filter_fn = |filter_val: &TestData| -> bool {
        match filter_val {
            TestData::Animal(animal) => animal.legs > 5,
            _ => false,
        }
    };

    let mut result = source_stream.take_latest_when(filter_stream, filter_fn);

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_dave()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_ant()))?;

    // Assert
    assert_eq!(
        *result.unwrap_next(500).await.unwrap().value(),
        TestData::person_dave()
    );
    result.assert_no_element_emitted(100).await;

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_ant()))?;

    // Assert
    assert_eq!(
        *result.unwrap_next(500).await.unwrap().value(),
        TestData::person_alice()
    );

    Ok(())
}

#[tokio::test]
async fn test_take_latest_when_multiple_triggers_no_source() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<i32>>();
    let (trigger_tx, trigger_stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut triggered_stream = source_stream.take_latest_when(trigger_stream, |_| true);

    // Act
    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 1)))?;
    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(20, 2)))?;
    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(30, 3)))?;

    // Assert
    triggered_stream.assert_no_element_emitted(100).await;

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(999, 4)))?;

    // Assert
    triggered_stream.assert_no_element_emitted(100).await;

    // Act
    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(40, 5)))?;

    // Assert
    assert!(matches!(
        triggered_stream.unwrap_next(500).await,
        StreamItem::Value(_)
    ));

    Ok(())
}

#[tokio::test]
async fn test_take_latest_when_propagates_error_from_filtered_trigger() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let (trigger_tx, trigger_stream) = test_channel_with_errors::<Sequenced<TestData>>();

    let filtered_trigger = trigger_stream.filter_ordered(|x| {
        if let TestData::Animal(a) = x {
            a.legs > 4
        } else {
            false
        }
    });

    let mut result = source_stream.take_latest_when(filtered_trigger, |_| true);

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
    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::animal_ant(),
        3,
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
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_bob(),
        4,
    )))?;
    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::animal_spider(),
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
async fn test_take_latest_when_propagates_error_from_mapped_source() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let (trigger_tx, trigger_stream) = test_channel_with_errors::<Sequenced<TestData>>();

    let mapped_source = source_stream.map_ordered(|x| {
        if let TestData::Person(p) = x.value() {
            Sequenced::with_timestamp(
                TestData::person(format!("{} Jr.", p.name), p.age),
                x.timestamp(),
            )
        } else {
            x.clone()
        }
    });

    let mut result = mapped_source.take_latest_when(trigger_stream, |t| {
        if let TestData::Animal(a) = t {
            a.legs > 2
        } else {
            false
        }
    });

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::person_alice(),
        1,
    )))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::animal_dog(),
        2,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(v) if matches!(v.value(), TestData::Person(p) if p.name == "Alice Jr.")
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
        TestData::person_bob(),
        3,
    )))?;
    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::animal_cat(),
        4,
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(v) if matches!(v.value(), TestData::Person(p) if p.name == "Bob Jr.")
    ));

    Ok(())
}

#[tokio::test]
async fn test_take_latest_when_propagates_source_error() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<i32>>();
    let (trigger_tx, trigger_stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut triggered_stream = source_stream.take_latest_when(trigger_stream, |_| true);

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 1)))?;
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(2, 2)))?;
    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 4)))?;

    // Assert
    assert!(matches!(
        triggered_stream.unwrap_next(500).await,
        StreamItem::Value(_)
    ));

    // Act
    source_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "Source error",
    )))?;

    // Assert
    assert!(matches!(
        triggered_stream.unwrap_next(500).await,
        StreamItem::Error(_)
    ));

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(3, 3)))?;
    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(20, 5)))?;

    // Assert
    assert!(matches!(
        triggered_stream.unwrap_next(500).await,
        StreamItem::Value(_)
    ));

    Ok(())
}

#[tokio::test]
async fn test_take_latest_when_propagates_trigger_error() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<i32>>();
    let (trigger_tx, trigger_stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut triggered_stream = source_stream.take_latest_when(trigger_stream, |_| true);

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 1)))?;

    // Assert
    triggered_stream.assert_no_element_emitted(500).await;

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(2, 2)))?;

    // Assert
    triggered_stream.assert_no_element_emitted(500).await;

    // Act
    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 3)))?;

    // Assert
    assert!(matches!(
        triggered_stream.unwrap_next(500).await,
        StreamItem::Value(_)
    ));

    // Act
    trigger_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "Trigger error",
    )))?;

    // Assert
    assert!(matches!(
        triggered_stream.unwrap_next(500).await,
        StreamItem::Error(_)
    ));

    // Act
    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(30, 5)))?;

    // Assert
    assert!(matches!(
        triggered_stream.unwrap_next(500).await,
        StreamItem::Value(_)
    ));

    Ok(())
}

#[tokio::test]
async fn test_take_latest_when_source_overwritten_between_triggers() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<i32>>();
    let (trigger_tx, trigger_stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut triggered_stream = source_stream.take_latest_when(trigger_stream, |_| true);

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(100, 1)))?;
    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 2)))?;

    // Assert
    assert_eq!(
        triggered_stream
            .unwrap_next(500)
            .await
            .unwrap()
            .into_inner(),
        100
    );

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(200, 3)))?;
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(300, 4)))?;
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(400, 5)))?;
    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(2, 6)))?;

    // Assert
    assert_eq!(
        triggered_stream
            .unwrap_next(500)
            .await
            .unwrap()
            .into_inner(),
        400
    );

    Ok(())
}

#[tokio::test]
async fn test_take_latest_when_source_publishes_before_filter() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel::<Sequenced<TestData>>();
    let (filter_tx, filter_stream) = test_channel::<Sequenced<TestData>>();

    let filter_fn = |filter_val: &TestData| -> bool {
        match filter_val {
            TestData::Animal(animal) => animal.legs > 5,
            _ => false,
        }
    };

    let mut result = source_stream.take_latest_when(filter_stream, filter_fn);

    // Act
    source_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_ant()))?;

    // Assert
    assert_eq!(
        *result.unwrap_next(500).await.unwrap().value(),
        TestData::person_alice()
    );

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;
    source_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    filter_tx.unbounded_send(Sequenced::new(TestData::animal_ant()))?;

    // Assert
    assert_eq!(
        *result.unwrap_next(500).await.unwrap().value(),
        TestData::person_bob()
    );

    Ok(())
}

#[tokio::test]
async fn test_take_latest_when_source_updates_dont_emit() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<i32>>();
    let (trigger_tx, trigger_stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut triggered_stream = source_stream.take_latest_when(trigger_stream, |_| true);

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 1)))?;
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(2, 2)))?;
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(3, 3)))?;
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(4, 4)))?;

    // Assert
    triggered_stream.assert_no_element_emitted(100).await;

    // Act
    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 5)))?;

    // Assert
    assert_eq!(
        triggered_stream
            .unwrap_next(500)
            .await
            .unwrap()
            .into_inner(),
        4
    );

    Ok(())
}

#[tokio::test]
async fn test_take_latest_when_trigger_before_source() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<i32>>();
    let (trigger_tx, trigger_stream) = test_channel_with_errors::<Sequenced<i32>>();

    let mut triggered_stream = source_stream.take_latest_when(trigger_stream, |_| true);

    // Act
    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 1)))?;

    // Assert
    triggered_stream.assert_no_element_emitted(100).await;

    // Act
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(42, 2)))?;

    // Assert
    triggered_stream.assert_no_element_emitted(100).await;

    // Act
    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(20, 3)))?;

    // Assert
    assert!(matches!(
        triggered_stream.unwrap_next(500).await,
        StreamItem::Value(_)
    ));

    Ok(())
}

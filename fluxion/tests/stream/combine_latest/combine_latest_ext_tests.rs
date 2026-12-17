// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::fluxion_subject::FluxionSubject;
use fluxion_core::stream_item::StreamItem;
use fluxion_core::timestamped::Timestamped;
use fluxion_rx::stream::combine_latest::combine_latest_ext::CombineLatestExt;
use fluxion_rx::stream::combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt;
use fluxion_rx::stream::combined_state::CombinedState;
use fluxion_rx::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::stream::take_items::take_items_ext::TakeItemsExt;
use fluxion_test_utils::data_variant::DataVariant;
use fluxion_test_utils::helpers::{test_channel, test_channel_with_errors, unwrap_value};
use fluxion_test_utils::sequenced::Sequenced;
use fluxion_test_utils::test_data::TestData;
use fluxion_test_utils::test_stream_ext::TestStreamExt;
use futures::Stream;
use futures::channel::mpsc::UnboundedSender;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

static COMBINE_FILTER: fn(&CombinedState<TestData, u64>) -> bool = |_| true;
static FILTER: fn(&CombinedState<TestData>) -> bool = |_: &CombinedState<TestData>| true;

/// Test template for `combine_latest` that verifies consistent stream-index-based ordering.
/// Sets up channels for Person/Animal/Plant in different orders, combines them, sends values, and asserts
/// that results are always in the order streams were registered (stream index 0, 1, 2),
/// not by enum variant order. This ensures predictable, deterministic output based on how
/// streams are passed to combine_latest.
async fn combine_latest_stream_order_test(
    stream1: DataVariant,
    stream2: DataVariant,
    stream3: DataVariant,
) -> Result<()> {
    // Arrange
    let expected_order = vec![
        match stream1 {
            DataVariant::Person => TestData::person_alice(),
            DataVariant::Animal => TestData::animal_dog(),
            DataVariant::Plant => TestData::plant_rose(),
        },
        match stream2 {
            DataVariant::Person => TestData::person_alice(),
            DataVariant::Animal => TestData::animal_dog(),
            DataVariant::Plant => TestData::plant_rose(),
        },
        match stream3 {
            DataVariant::Person => TestData::person_alice(),
            DataVariant::Animal => TestData::animal_dog(),
            DataVariant::Plant => TestData::plant_rose(),
        },
    ];

    let (person_tx, person_stream) = test_channel::<Sequenced<TestData>>();
    let (animal_tx, animal_stream) = test_channel::<Sequenced<TestData>>();
    let (plant_tx, plant_stream) = test_channel::<Sequenced<TestData>>();

    let mut registered_streams = vec![
        (DataVariant::Person, person_stream),
        (DataVariant::Animal, animal_stream),
        (DataVariant::Plant, plant_stream),
    ];

    let ordered_streams: Vec<_> = vec![&stream1, &stream2, &stream3]
        .into_iter()
        .map(|variant| {
            let idx = registered_streams
                .iter()
                .position(|(o, _)| {
                    matches!(
                        (o, variant),
                        (DataVariant::Person, DataVariant::Person)
                            | (DataVariant::Animal, DataVariant::Animal)
                            | (DataVariant::Plant, DataVariant::Plant)
                    )
                })
                .unwrap();
            registered_streams.remove(idx).1
        })
        .collect();

    let mut stream_iter = ordered_streams.into_iter();
    let first_stream = stream_iter.next().unwrap();
    let remaining_streams: Vec<_> = stream_iter.collect();

    let mut result = first_stream.combine_latest(remaining_streams, FILTER);

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    plant_tx.unbounded_send(Sequenced::new(TestData::plant_rose()))?;

    // Assert
    assert_eq!(
        result
            .unwrap_next(500)
            .await
            .unwrap()
            .into_inner()
            .values()
            .clone(),
        expected_order
    );

    Ok(())
}

/// Test template for `combine_latest` that verifies consistent enum-based ordering regardless of send sequence.
/// Sets up channels for Person/Animal/Plant, combines streams, sends in specified Variant, and asserts
/// that results are always in enum variant Variant (Person, Animal, Plant) determined by the Ord trait,
/// not by send Variant. Called with different permutations to validate that ordering is based on enum
/// definition rather than temporal arrival sequence.
async fn combine_latest_template_test(
    order1: DataVariant,
    order2: DataVariant,
    order3: DataVariant,
) -> Result<()> {
    // Arrange
    let (person_tx, person_stream) = test_channel::<Sequenced<TestData>>();
    let (animal_tx, animal_stream) = test_channel::<Sequenced<TestData>>();
    let (plant_tx, plant_stream) = test_channel::<Sequenced<TestData>>();

    let senders = vec![person_tx, animal_tx, plant_tx];

    let mut result = person_stream.combine_latest(vec![animal_stream, plant_stream], FILTER);

    // Act
    send_variant(&order1, &senders)?;
    send_variant(&order2, &senders)?;
    send_variant(&order3, &senders)?;

    // Assert
    assert_eq!(
        result
            .unwrap_next(500)
            .await
            .unwrap()
            .into_inner()
            .values()
            .clone(),
        vec![
            TestData::person_alice(),
            TestData::animal_dog(),
            TestData::plant_rose()
        ]
    );

    Ok(())
}

async fn expect_next_combined_equals<S, T>(stream: &mut S, expected: &[TestData])
where
    S: Stream<Item = StreamItem<T>> + Unpin,
    T: Timestamped<Inner = CombinedState<TestData>>,
{
    let state = unwrap_value(Some(stream.unwrap_next(100).await));
    let actual: Vec<TestData> = state.clone().into_inner().values().clone();
    assert_eq!(actual, expected);
}

fn send_variant(
    variant: &DataVariant,
    senders: &[UnboundedSender<Sequenced<TestData>>],
) -> Result<()> {
    match variant {
        DataVariant::Person => {
            senders[0].unbounded_send(Sequenced::new(TestData::person_alice()))?
        }
        DataVariant::Animal => senders[1].unbounded_send(Sequenced::new(TestData::animal_dog()))?,
        DataVariant::Plant => senders[2].unbounded_send(Sequenced::new(TestData::plant_rose()))?,
    }

    Ok(())
}

#[tokio::test]
async fn subject_at_end_forwarding_chain_propagates_error() -> Result<()> {
    // Arrange
    let (tx, rx) = test_channel_with_errors::<Sequenced<TestData>>();
    let subject: FluxionSubject<Sequenced<TestData>> = FluxionSubject::new();

    let mut combined = rx.combine_latest(vec![subject.subscribe().unwrap()], |_| true);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::plant_rose())))?;
    subject.send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;

    // Assert
    assert!(matches!(
        combined.unwrap_next(200).await,
        StreamItem::Value(ref combined_state) if {
            let values = combined_state.values();
            values.len() == 2 &&
                matches!(values[0], TestData::Plant(ref p) if p.species == "Rose") &&
                matches!(values[1], TestData::Person(ref p) if p.name == "Alice")
        }
    ));

    // Act
    subject.send(StreamItem::Error(FluxionError::stream_error("sink fail")))?;

    // Assert
    assert!(matches!(
        combined.unwrap_next(200).await,
        StreamItem::Error(FluxionError::StreamProcessingError { context }) if context == "sink fail"
    ));

    Ok(())
}

#[tokio::test]
async fn subject_combine_latest_then_take_items_limits_output() -> Result<()> {
    // Arrange
    let primary: FluxionSubject<Sequenced<TestData>> = FluxionSubject::new();
    let (secondary_tx, secondary_rx) = test_channel::<Sequenced<TestData>>();

    let mut stream = primary
        .subscribe()
        .unwrap()
        .combine_latest(vec![secondary_rx], |_| true)
        .take_items(2);

    // Act
    secondary_tx.unbounded_send(Sequenced::new(TestData::plant_fern()))?;
    primary.send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;
    primary.send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?;

    let first = stream.unwrap_next(200).await.unwrap().into_inner();
    let vals = first.values();

    // Assert
    assert!(matches!(vals[0], TestData::Person(ref p) if p.name == "Alice"));
    assert!(matches!(vals[1], TestData::Plant(ref p) if p.species == "Fern"));

    // Act
    let second = stream.unwrap_next(200).await.unwrap().into_inner();
    let vals = second.values();

    // Assert
    assert!(matches!(vals[0], TestData::Person(ref p) if p.name == "Bob"));
    assert!(matches!(vals[1], TestData::Plant(ref p) if p.species == "Fern"));
    Ok(())
}

#[tokio::test]
async fn subject_combined_with_stream_via_combine_latest() -> Result<()> {
    // Arrange
    let (primary_tx, primary_rx) = test_channel::<Sequenced<TestData>>();
    let gate_subject: FluxionSubject<Sequenced<TestData>> = FluxionSubject::new();

    let mut combined = primary_rx.combine_latest(vec![gate_subject.subscribe().unwrap()], |_| true);

    // Act
    gate_subject.send(StreamItem::Value(Sequenced::new(
        TestData::plant_sunflower(),
    )))?;
    primary_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?; // first combined output

    let first = combined.unwrap_next(200).await.unwrap().into_inner();
    let vals = first.values();

    // Assert
    assert!(
        matches!(vals[0], TestData::Person(ref p) if p.name == "Alice")
            && matches!(vals[1], TestData::Plant(ref plant) if plant.species == "Sunflower")
    );

    // Act
    primary_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?; // second combined output
    let second = combined.unwrap_next(200).await.unwrap().into_inner();
    let vals = second.values();

    // Assert
    assert!(
        matches!(vals[0], TestData::Person(ref p) if p.name == "Bob")
            && matches!(vals[1], TestData::Plant(ref plant) if plant.species == "Sunflower")
    );
    Ok(())
}

#[tokio::test]
async fn test_combine_latest_all_streams_have_published_different_order_emits_updates() -> Result<()>
{
    // Arrange
    let _ =
        combine_latest_template_test(DataVariant::Plant, DataVariant::Animal, DataVariant::Person)
            .await;
    let _ =
        combine_latest_template_test(DataVariant::Plant, DataVariant::Person, DataVariant::Animal)
            .await;
    let _ =
        combine_latest_template_test(DataVariant::Animal, DataVariant::Plant, DataVariant::Person)
            .await;
    let _ =
        combine_latest_template_test(DataVariant::Animal, DataVariant::Person, DataVariant::Plant)
            .await;
    let _ =
        combine_latest_template_test(DataVariant::Person, DataVariant::Animal, DataVariant::Plant)
            .await;
    let _ =
        combine_latest_template_test(DataVariant::Person, DataVariant::Plant, DataVariant::Animal)
            .await;

    // Act & Assert - covered by combine_latest_template_test calls above

    Ok(())
}

#[tokio::test]
async fn test_combine_latest_all_streams_have_published_emits_updates() -> Result<()> {
    // Arrange
    let (person_tx, person_stream) = test_channel::<Sequenced<TestData>>();
    let (animal_tx, animal_stream) = test_channel::<Sequenced<TestData>>();
    let (plant_tx, plant_stream) = test_channel::<Sequenced<TestData>>();

    let mut result = person_stream.combine_latest(vec![animal_stream, plant_stream], FILTER);

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    plant_tx.unbounded_send(Sequenced::new(TestData::plant_rose()))?;

    // Assert
    expect_next_combined_equals(
        &mut result,
        &[
            TestData::person_alice(),
            TestData::animal_dog(),
            TestData::plant_rose(),
        ],
    )
    .await;

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    expect_next_combined_equals(
        &mut result,
        &[
            TestData::person_bob(),
            TestData::animal_dog(),
            TestData::plant_rose(),
        ],
    )
    .await;

    // Act
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_spider()))?;

    // Assert
    expect_next_combined_equals(
        &mut result,
        &[
            TestData::person_bob(),
            TestData::animal_spider(),
            TestData::plant_rose(),
        ],
    )
    .await;

    // Act
    plant_tx.unbounded_send(Sequenced::new(TestData::plant_sunflower()))?;

    // Assert
    expect_next_combined_equals(
        &mut result,
        &[
            TestData::person_bob(),
            TestData::animal_spider(),
            TestData::plant_sunflower(),
        ],
    )
    .await;

    Ok(())
}

#[tokio::test]
async fn test_combine_latest_different_stream_order_emits_consistent_results() -> Result<()> {
    // Arrange & Act & Assert - covered by combine_latest_stream_order_test calls below
    let _ = combine_latest_stream_order_test(
        DataVariant::Person,
        DataVariant::Animal,
        DataVariant::Plant,
    )
    .await;
    let _ = combine_latest_stream_order_test(
        DataVariant::Person,
        DataVariant::Plant,
        DataVariant::Animal,
    )
    .await;
    let _ = combine_latest_stream_order_test(
        DataVariant::Animal,
        DataVariant::Person,
        DataVariant::Plant,
    )
    .await;
    let _ = combine_latest_stream_order_test(
        DataVariant::Animal,
        DataVariant::Plant,
        DataVariant::Person,
    )
    .await;
    let _ = combine_latest_stream_order_test(
        DataVariant::Plant,
        DataVariant::Person,
        DataVariant::Animal,
    )
    .await;
    let _ = combine_latest_stream_order_test(
        DataVariant::Plant,
        DataVariant::Animal,
        DataVariant::Person,
    )
    .await;

    Ok(())
}

#[tokio::test]
async fn test_combine_latest_empty_streams() -> Result<()> {
    // Arrange
    let (person_tx, person_stream) = test_channel::<Sequenced<TestData>>();
    let (animal_tx, animal_stream) = test_channel::<Sequenced<TestData>>();
    let (plant_tx, plant_stream) = test_channel::<Sequenced<TestData>>();

    let mut result = person_stream.combine_latest(vec![animal_stream, plant_stream], FILTER);

    // Act
    drop(person_tx);
    drop(animal_tx);
    drop(plant_tx);

    // Assert
    result.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_combine_latest_error_at_start() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel_with_errors::<Sequenced<i32>>();
    let (tx2, stream2) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result = stream1.combine_latest(vec![stream2], |_| true);

    // Act
    tx1.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "Immediate error",
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 1)))?;
    tx2.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 3)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    drop(tx1);
    drop(tx2);

    Ok(())
}

#[tokio::test]
async fn test_combine_latest_filter_alternates_between_true_false() -> Result<()> {
    // Arrange
    let (person_tx, person_stream) = test_channel::<Sequenced<TestData>>();
    let (animal_tx, animal_stream) = test_channel::<Sequenced<TestData>>();

    let filter = |state: &CombinedState<TestData>| {
        let values = state.values();
        if values.is_empty() {
            false
        } else {
            values[0] == TestData::person_alice() || values[0] == TestData::person_charlie()
        }
    };

    let mut result = person_stream.combine_latest(vec![animal_stream], filter);

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    expect_next_combined_equals(
        &mut result,
        &[TestData::person_alice(), TestData::animal_dog()],
    )
    .await;

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    expect_next_combined_equals(
        &mut result,
        &[TestData::person_charlie(), TestData::animal_dog()],
    )
    .await;

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_diane()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_spider()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    expect_next_combined_equals(
        &mut result,
        &[TestData::person_alice(), TestData::animal_spider()],
    )
    .await;

    Ok(())
}

#[tokio::test]
#[should_panic(expected = "Filter function panicked on purpose")]
async fn test_combine_latest_filter_function_panics() {
    // Arrange
    let (person_tx, person_stream) = test_channel::<Sequenced<TestData>>();
    let (animal_tx, animal_stream) = test_channel::<Sequenced<TestData>>();

    let call_count = Arc::new(AtomicUsize::new(0));
    let filter = move |_state: &CombinedState<TestData>| {
        let count = call_count.fetch_add(1, Ordering::SeqCst);
        if count == 1 {
            panic!("Filter function panicked on purpose");
        }
        true
    };

    let mut result = person_stream.combine_latest(vec![animal_stream], filter);

    // Act
    person_tx
        .unbounded_send(Sequenced::new(TestData::person_alice()))
        .unwrap();
    animal_tx
        .unbounded_send(Sequenced::new(TestData::animal_dog()))
        .unwrap();

    let _ = result.unwrap_next(100).await;

    person_tx
        .unbounded_send(Sequenced::new(TestData::person_bob()))
        .unwrap();

    // Assert
    let _ = result.unwrap_next(100).await;
}

#[tokio::test]
async fn test_combine_latest_filter_predicate_continues_after_error() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel_with_errors::<Sequenced<i32>>();
    let (tx2, stream2) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result = stream1.combine_latest(vec![stream2], |state| state.values()[0] > 1);

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 1)))?;
    tx2.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 4)))?;

    tx1.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "Error in middle",
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(2, 2)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(0, 3)))?;
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(3, 5)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    // Act
    drop(tx1);
    drop(tx2);

    // Assert
    Ok(())
}

#[tokio::test]
async fn test_combine_latest_filter_rejects_initial_state() -> Result<()> {
    // Arrange
    let (person_tx, person_stream) = test_channel::<Sequenced<TestData>>();
    let (animal_tx, animal_stream) = test_channel::<Sequenced<TestData>>();

    let filter = |state: &CombinedState<TestData>| {
        let values = state.values();
        if values.len() == 2 {
            !(values[0] == TestData::person_alice() && values[1] == TestData::animal_dog())
        } else {
            true
        }
    };

    let mut result = person_stream.combine_latest(vec![animal_stream], filter);

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    expect_next_combined_equals(
        &mut result,
        &[TestData::person_bob(), TestData::animal_dog()],
    )
    .await;

    Ok(())
}

#[tokio::test]
async fn test_combine_latest_multiple_errors_from_different_streams() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel_with_errors::<Sequenced<i32>>();
    let (tx2, stream2) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result = stream1.combine_latest(vec![stream2], |_| true);

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 1)))?;
    tx2.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 2)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    // Act
    tx1.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 1")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx2.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 2")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(2, 3)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    drop(tx1);
    drop(tx2);

    Ok(())
}

#[tokio::test]
async fn test_combine_latest_not_all_streams_have_published_does_not_emit() -> Result<()> {
    // Arrange
    let (person_tx, person_stream) = test_channel::<Sequenced<TestData>>();
    let (animal_tx, animal_stream) = test_channel::<Sequenced<TestData>>();
    let (_plant_tx, plant_stream) = test_channel::<Sequenced<TestData>>();

    let mut result = person_stream.combine_latest(vec![animal_stream, plant_stream], FILTER);

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    Ok(())
}

#[tokio::test]
async fn test_combine_latest_propagates_error_from_primary_stream() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel_with_errors::<Sequenced<i32>>();
    let (tx2, stream2) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result = stream1.combine_latest(vec![stream2], |_| true);

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 1)))?;
    tx2.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 2)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    // Act
    tx1.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "Primary error",
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(3, 5)))?;
    tx2.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(20, 4)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    drop(tx1);
    drop(tx2);

    Ok(())
}

#[tokio::test]
async fn test_combine_latest_propagates_error_from_secondary_stream() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel_with_errors::<Sequenced<i32>>();
    let (tx2, stream2) = test_channel_with_errors::<Sequenced<i32>>();

    let mut result = stream1.combine_latest(vec![stream2], |_| true);

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 1)))?;
    tx2.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 3)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    // Act
    tx2.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "Secondary error",
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx2.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(30, 5)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    drop(tx1);
    drop(tx2);

    Ok(())
}

#[tokio::test]
async fn test_combine_latest_secondary_closes_after_initial_emission_continues() -> Result<()> {
    // Arrange
    let (person_tx, person_stream) = test_channel::<Sequenced<TestData>>();
    let (animal_tx, animal_stream) = test_channel::<Sequenced<TestData>>();
    let (plant_tx, plant_stream) = test_channel::<Sequenced<TestData>>();

    let mut result = person_stream.combine_latest(vec![animal_stream, plant_stream], FILTER);

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    plant_tx.unbounded_send(Sequenced::new(TestData::plant_rose()))?;
    let state = result.unwrap_next(500).await.unwrap();
    let actual: Vec<TestData> = state.clone().into_inner().values().clone();

    // Assert
    assert_eq!(
        actual,
        vec![
            TestData::person_alice(),
            TestData::animal_dog(),
            TestData::plant_rose()
        ]
    );

    drop(plant_tx);

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    let state = result.unwrap_next(500).await.unwrap();
    let actual: Vec<TestData> = state.clone().into_inner().values().clone();

    // Assert
    assert_eq!(
        actual,
        vec![
            TestData::person_bob(),
            TestData::animal_dog(),
            TestData::plant_rose()
        ]
    );

    // Act
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_spider()))?;
    let state = result.unwrap_next(500).await.unwrap();
    let actual: Vec<TestData> = state.clone().into_inner().values().clone();

    // Assert
    assert_eq!(
        actual,
        vec![
            TestData::person_bob(),
            TestData::animal_spider(),
            TestData::plant_rose()
        ]
    );

    Ok(())
}

#[tokio::test]
async fn test_combine_latest_stream_closes_before_publish_no_output() -> Result<()> {
    // Arrange
    let (person_tx, person_stream) = test_channel::<Sequenced<TestData>>();
    let (animal_tx, animal_stream) = test_channel::<Sequenced<TestData>>();
    let (plant_tx, plant_stream) = test_channel::<Sequenced<TestData>>();

    let mut result = person_stream.combine_latest(vec![animal_stream, plant_stream], FILTER);

    // Act
    drop(plant_tx);

    person_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    drop(person_tx);
    drop(animal_tx);

    result.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_combine_latest_with_identical_streams_emits_updates() -> Result<()> {
    // Arrange
    let (stream1_tx, stream1) = test_channel::<Sequenced<TestData>>();
    let (stream2_tx, stream2) = test_channel::<Sequenced<TestData>>();

    let mut result = stream1.combine_latest(vec![stream2], FILTER);

    // Act
    stream1_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    stream2_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    expect_next_combined_equals(
        &mut result,
        &[TestData::person_alice(), TestData::person_bob()],
    )
    .await;

    // Act
    stream1_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    expect_next_combined_equals(
        &mut result,
        &[TestData::person_charlie(), TestData::person_bob()],
    )
    .await;

    // Act
    stream2_tx.unbounded_send(Sequenced::new(TestData::person_diane()))?;

    // Assert
    expect_next_combined_equals(
        &mut result,
        &[TestData::person_charlie(), TestData::person_diane()],
    )
    .await;

    Ok(())
}

#[tokio::test]
async fn test_combine_with_previous_then_combine_latest_propagates_error() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel_with_errors::<Sequenced<TestData>>();
    let (tx2, stream2) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut result = stream1
        .combine_with_previous()
        .combine_latest(vec![stream2.combine_with_previous()], |_| true);

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;
    tx2.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    // Act
    tx1.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "Previous error",
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    Ok(())
}

#[tokio::test]
async fn test_filter_ordered_then_combine_latest_propagates_error() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel_with_errors::<Sequenced<TestData>>();
    let (tx2, stream2) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut result = stream1
        .filter_ordered(|_| true)
        .combine_latest(vec![stream2], |_| true);

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;
    tx2.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    // Act
    tx1.unbounded_send(StreamItem::Error(FluxionError::stream_error(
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
async fn test_fluxion_stream_combine_latest_composition() -> Result<()> {
    // Arrange
    let (person_tx, person_stream) = test_channel::<Sequenced<TestData>>();
    let (animal_tx, animal_stream) = test_channel::<Sequenced<TestData>>();
    let (plant_tx, plant_stream) = test_channel::<Sequenced<TestData>>();

    let mut combined =
        person_stream.combine_latest(vec![animal_stream, plant_stream], COMBINE_FILTER);

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    plant_tx.unbounded_send(Sequenced::new(TestData::plant_rose()))?;

    // Assert
    let element = unwrap_value(Some(combined.unwrap_next(500).await));
    let inner = element.clone().into_inner();
    let state = inner.values();
    assert_eq!(state.len(), 3);
    assert_eq!(state[0], TestData::person_alice());
    assert_eq!(state[1], TestData::animal_dog());
    assert_eq!(state[2], TestData::plant_rose());

    Ok(())
}

#[tokio::test]
async fn test_map_ordered_then_combine_latest_propagates_error() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel_with_errors::<Sequenced<TestData>>();
    let (tx2, stream2) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut result = stream1
        .map_ordered(|x| x)
        .combine_latest(vec![stream2], |_| true);

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;
    tx2.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    // Act
    tx1.unbounded_send(StreamItem::Error(FluxionError::stream_error("Map error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    Ok(())
}

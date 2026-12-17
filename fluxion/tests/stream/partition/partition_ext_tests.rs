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
use fluxion_rx::stream::distinct_until_changed::distinct_until_changed_ext::DistinctUntilChangedExt;
use fluxion_rx::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::stream::ordered_merge::ordered_stream_ext::OrderedStreamExt;
use fluxion_rx::stream::partition::partition_ext::PartitionExt;
use fluxion_rx::stream::partition::partitioned::Partitioned;
use fluxion_rx::stream::scan_ordered::scan_ordered_ext::ScanOrderedExt;
use fluxion_rx::stream::share::share_ext::ShareExt;
use fluxion_rx::stream::skip_items::skip_items_ext::SkipItemsExt;
use fluxion_rx::stream::take_items::take_items_ext::TakeItemsExt;
use fluxion_rx::stream::with_latest_from::with_latest_from_ext::WithLatestFromExt;
use fluxion_test_utils::helpers::{test_channel, test_channel_with_errors, unwrap_value};
use fluxion_test_utils::sequenced::Sequenced;
use fluxion_test_utils::test_data::TestData;
use fluxion_test_utils::test_stream_ext::TestStreamExt;
use futures::channel::oneshot;
use futures::stream::repeat_with;
use tokio::task::yield_now;

#[tokio::test]
async fn partition_both_streams_dropped_releases_an_always_ready_source() {
    // Arrange
    let (released_tx, released_rx) = oneshot::channel::<()>();
    let source = repeat_with(move || {
        let _held = &released_tx;
        StreamItem::Value(Sequenced::new(1))
    });
    let Partitioned {
        matching,
        non_matching,
    } = source.partition(|value: &i32| *value > 0);

    // Act
    drop(matching);
    drop(non_matching);

    // Assert
    assert!(released_rx.await.is_err());
}

#[tokio::test]
async fn test_filter_ordered_then_partition() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();

    let adults = stream.filter_ordered(|data| match data {
        TestData::Person(p) => p.age >= 18,
        _ => false,
    });
    let Partitioned {
        matching: mut seniors,
        non_matching: mut young_adults,
    } = adults.partition(|data| match data {
        TestData::Person(p) => p.age >= 35,
        _ => false,
    });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_dave()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_diane()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(young_adults.unwrap_next(500).await)).value(),
        &TestData::person_alice()
    );
    assert_eq!(
        unwrap_value(Some(seniors.unwrap_next(500).await)).value(),
        &TestData::person_charlie()
    );
    assert_eq!(
        unwrap_value(Some(young_adults.unwrap_next(500).await)).value(),
        &TestData::person_dave()
    );
    assert_eq!(
        unwrap_value(Some(seniors.unwrap_next(500).await)).value(),
        &TestData::person_diane()
    );

    Ok(())
}

#[tokio::test]
async fn test_filter_then_partition_error_propagation() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let persons_only = stream.filter_ordered(|data| matches!(data, TestData::Person(_)));
    let Partitioned {
        matching: mut adults,
        non_matching: mut young,
    } = persons_only.partition(|data| match data {
        TestData::Person(p) => p.age >= 30,
        _ => false,
    });

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?; // age 25 - young
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?; // age 30 - adult
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "filter chain error",
    )))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(young.unwrap_next(500).await)).value(),
        &TestData::person_alice()
    );
    assert_eq!(
        unwrap_value(Some(adults.unwrap_next(500).await)).value(),
        &TestData::person_bob()
    );
    assert!(matches!(
        adults.unwrap_next(500).await,
        StreamItem::Error(_)
    ));
    assert!(matches!(young.unwrap_next(500).await, StreamItem::Error(_)));

    Ok(())
}

#[tokio::test]
async fn test_map_ordered_then_partition() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();

    let leg_counts = stream.map_ordered(|s: Sequenced<TestData>| match s.into_inner() {
        TestData::Animal(a) => Sequenced::new(a.legs),
        _ => Sequenced::new(0),
    });
    let Partitioned {
        matching: mut many_legs,
        non_matching: mut few_legs,
    } = leg_counts.partition(|&legs| legs >= 4);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::animal_bird()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_spider()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(few_legs.unwrap_next(500).await)).into_inner(),
        2
    );
    assert_eq!(
        unwrap_value(Some(many_legs.unwrap_next(500).await)).into_inner(),
        4
    );
    assert_eq!(
        unwrap_value(Some(many_legs.unwrap_next(500).await)).into_inner(),
        8
    );

    Ok(())
}

#[tokio::test]
async fn test_map_then_partition_error_propagation() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let ages = stream.map_ordered(|s: Sequenced<TestData>| match s.into_inner() {
        TestData::Person(p) => Sequenced::new(p.age),
        _ => Sequenced::new(0),
    });
    let Partitioned {
        matching: mut adults,
        non_matching: mut young,
    } = ages.partition(|&age| age >= 30);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "map chain error",
    )))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(young.unwrap_next(500).await)).into_inner(),
        25
    );
    assert_eq!(
        unwrap_value(Some(adults.unwrap_next(500).await)).into_inner(),
        30
    );
    assert!(matches!(young.unwrap_next(500).await, StreamItem::Error(_)));
    assert!(matches!(
        adults.unwrap_next(500).await,
        StreamItem::Error(_)
    ));

    Ok(())
}

#[tokio::test]
async fn test_partition_age_threshold() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let Partitioned {
        matching: mut over_30,
        non_matching: mut under_or_equal_30,
    } = stream.partition(|data| match data {
        TestData::Person(p) => p.age > 30,
        _ => false,
    });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?; // 30 - under or equal
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?; // 35 - over
    tx.unbounded_send(Sequenced::new(TestData::person_diane()))?; // 40 - over
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?; // 25 - under

    // Assert
    assert_eq!(
        unwrap_value(Some(under_or_equal_30.unwrap_next(500).await)).value(),
        &TestData::person_alice()
    );
    assert_eq!(
        unwrap_value(Some(over_30.unwrap_next(500).await)).value(),
        &TestData::person_charlie()
    );
    assert_eq!(
        unwrap_value(Some(over_30.unwrap_next(500).await)).value(),
        &TestData::person_diane()
    );
    assert_eq!(
        unwrap_value(Some(under_or_equal_30.unwrap_next(500).await)).value(),
        &TestData::person_bob()
    );

    Ok(())
}

#[tokio::test]
async fn test_partition_all_to_false() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let Partitioned {
        matching: mut true_stream,
        non_matching: mut false_stream,
    } = stream.partition(|_: &TestData| false);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    drop(tx);

    // Assert
    assert_eq!(
        unwrap_value(Some(false_stream.unwrap_next(500).await)).value(),
        &TestData::person_alice()
    );
    assert_eq!(
        unwrap_value(Some(false_stream.unwrap_next(500).await)).value(),
        &TestData::person_bob()
    );
    assert_eq!(
        unwrap_value(Some(false_stream.unwrap_next(500).await)).value(),
        &TestData::animal_dog()
    );
    false_stream.assert_ended(500).await;
    true_stream.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_partition_all_to_true() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let Partitioned {
        matching: mut true_stream,
        non_matching: mut false_stream,
    } = stream.partition(|_: &TestData| true);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    drop(tx);

    // Assert
    assert_eq!(
        unwrap_value(Some(true_stream.unwrap_next(500).await)).value(),
        &TestData::person_alice()
    );
    assert_eq!(
        unwrap_value(Some(true_stream.unwrap_next(500).await)).value(),
        &TestData::person_bob()
    );
    assert_eq!(
        unwrap_value(Some(true_stream.unwrap_next(500).await)).value(),
        &TestData::animal_dog()
    );
    true_stream.assert_ended(500).await;
    false_stream.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_partition_basic_predicate() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let Partitioned {
        matching: mut persons,
        non_matching: mut non_persons,
    } = stream.partition(|data| matches!(data, TestData::Person(_)));

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(persons.unwrap_next(500).await)).value(),
        &TestData::person_alice()
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(non_persons.unwrap_next(500).await)).value(),
        &TestData::animal_dog()
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(persons.unwrap_next(500).await)).value(),
        &TestData::person_bob()
    );

    Ok(())
}

#[tokio::test]
async fn test_partition_by_animal_legs() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let Partitioned {
        matching: mut four_legged,
        non_matching: mut other_legged,
    } = stream.partition(|data| match data {
        TestData::Animal(a) => a.legs == 4,
        _ => false,
    });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?; // 4 legs
    tx.unbounded_send(Sequenced::new(TestData::animal_spider()))?; // 8 legs
    tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?; // 4 legs
    tx.unbounded_send(Sequenced::new(TestData::animal_bird()))?; // 2 legs

    // Assert
    assert_eq!(
        unwrap_value(Some(four_legged.unwrap_next(500).await)).value(),
        &TestData::animal_dog()
    );
    assert_eq!(
        unwrap_value(Some(other_legged.unwrap_next(500).await)).value(),
        &TestData::animal_spider()
    );
    assert_eq!(
        unwrap_value(Some(four_legged.unwrap_next(500).await)).value(),
        &TestData::animal_cat()
    );
    assert_eq!(
        unwrap_value(Some(other_legged.unwrap_next(500).await)).value(),
        &TestData::animal_bird()
    );

    Ok(())
}

#[tokio::test]
async fn test_partition_by_type() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let Partitioned {
        matching: mut animals,
        non_matching: mut non_animals,
    } = stream.partition(|data| matches!(data, TestData::Animal(_)));

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    tx.unbounded_send(Sequenced::new(TestData::plant_rose()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_spider()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    // Non-animals: Alice, Rose, Bob
    assert_eq!(
        unwrap_value(Some(non_animals.unwrap_next(500).await)).value(),
        &TestData::person_alice()
    );
    assert_eq!(
        unwrap_value(Some(non_animals.unwrap_next(500).await)).value(),
        &TestData::plant_rose()
    );
    assert_eq!(
        unwrap_value(Some(non_animals.unwrap_next(500).await)).value(),
        &TestData::person_bob()
    );

    // Animals: Dog, Spider
    assert_eq!(
        unwrap_value(Some(animals.unwrap_next(500).await)).value(),
        &TestData::animal_dog()
    );
    assert_eq!(
        unwrap_value(Some(animals.unwrap_next(500).await)).value(),
        &TestData::animal_spider()
    );

    Ok(())
}

#[tokio::test]
async fn test_partition_completes_both_on_close() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let Partitioned {
        matching: mut persons,
        non_matching: mut non_persons,
    } = stream.partition(|data| matches!(data, TestData::Person(_)));

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    drop(tx); // Close the source

    // Assert
    let _ = persons.unwrap_next(500).await;
    let _ = non_persons.unwrap_next(500).await;

    // Both should now be ended
    persons.assert_ended(500).await;
    non_persons.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_partition_drop_both_streams_gracefully() -> Result<()> {
    // Arrange
    // This tests that dropping both streams doesn't panic or leak resources
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let Partitioned {
        matching: persons,
        non_matching: non_persons,
    } = stream.partition(|data| matches!(data, TestData::Person(_)));

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Drop both partition streams - task should be cancelled gracefully
    drop(persons);
    drop(non_persons);

    // Let the task run and notice the cancellation
    yield_now().await;

    // Assert
    // Test passes if no panic occurred - resources are cleaned up properly
    Ok(())
}

#[tokio::test]
async fn test_partition_drop_one_stream_early() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let Partitioned {
        matching: mut persons,
        non_matching: non_persons,
    } = stream.partition(|data| matches!(data, TestData::Person(_)));

    // Drop the non_persons stream immediately
    drop(non_persons);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?; // Goes to dropped stream - should be discarded
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?; // Goes to dropped stream - should be discarded
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;
    drop(tx);

    // Assert
    assert_eq!(
        unwrap_value(Some(persons.unwrap_next(500).await)).value(),
        &TestData::person_alice()
    );
    assert_eq!(
        unwrap_value(Some(persons.unwrap_next(500).await)).value(),
        &TestData::person_bob()
    );
    assert_eq!(
        unwrap_value(Some(persons.unwrap_next(500).await)).value(),
        &TestData::person_charlie()
    );
    persons.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_partition_empty_stream() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let Partitioned {
        matching: mut true_stream,
        non_matching: mut false_stream,
    } = stream.partition(|_| true);

    // Act
    drop(tx); // Close the channel

    // Assert
    true_stream.assert_ended(500).await;
    false_stream.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_partition_error_after_values() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let Partitioned {
        matching: mut persons,
        non_matching: mut non_persons,
    } = stream.partition(|data| matches!(data, TestData::Person(_)));

    // Act - send values then error
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "error after values",
    )))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(persons.unwrap_next(500).await)).value(),
        &TestData::person_alice()
    );
    assert_eq!(
        unwrap_value(Some(persons.unwrap_next(500).await)).value(),
        &TestData::person_bob()
    );

    // Error should arrive on both streams
    assert!(matches!(
        persons.unwrap_next(500).await,
        StreamItem::Error(_)
    ));

    assert!(matches!(
        non_persons.unwrap_next(500).await,
        StreamItem::Error(_)
    ));

    Ok(())
}

#[tokio::test]
async fn test_partition_error_message_preserved() -> Result<()> {
    // Arrange - partition by type
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let Partitioned {
        matching: mut persons,
        non_matching: mut non_persons,
    } = stream.partition(|data| matches!(data, TestData::Person(_)));

    // Act
    let error_msg = "custom partition error";
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(error_msg)))?;

    // Assert
    let result1 = persons.unwrap_next(500).await;
    if let StreamItem::Error(e) = result1 {
        assert!(e.to_string().contains(error_msg));
    } else {
        panic!("Expected error on persons stream");
    }

    let result2 = non_persons.unwrap_next(500).await;
    if let StreamItem::Error(e) = result2 {
        assert!(e.to_string().contains(error_msg));
    } else {
        panic!("Expected error on non_persons stream");
    }

    Ok(())
}

#[tokio::test]
async fn test_partition_error_terminates_downstream_chains() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let Partitioned {
        matching: persons,
        non_matching: animals,
    } = stream.partition(|data| matches!(data, TestData::Person(_)));

    let mut persons_chain = persons
        .map_ordered(|s: Sequenced<TestData>| match s.into_inner() {
            TestData::Person(p) => Sequenced::new(p.age),
            _ => Sequenced::new(0),
        })
        .filter_ordered(|&age| age >= 25);

    let mut animals_chain = animals
        .map_ordered(|s: Sequenced<TestData>| match s.into_inner() {
            TestData::Animal(a) => Sequenced::new(a.legs),
            _ => Sequenced::new(0),
        })
        .filter_ordered(|&legs| legs > 2);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?; // age 25
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::animal_dog())))?; // 4 legs
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "chain termination",
    )))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(persons_chain.unwrap_next(500).await)).into_inner(),
        25
    );
    assert_eq!(
        unwrap_value(Some(animals_chain.unwrap_next(500).await)).into_inner(),
        4
    );
    assert!(matches!(
        persons_chain.unwrap_next(500).await,
        StreamItem::Error(_)
    ));
    assert!(matches!(
        animals_chain.unwrap_next(500).await,
        StreamItem::Error(_)
    ));
    persons_chain.assert_ended(500).await;
    animals_chain.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_partition_error_terminates_routing() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let Partitioned {
        matching: mut persons,
        non_matching: mut non_persons,
    } = stream.partition(|data| matches!(data, TestData::Person(_)));

    // Act - send error
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "termination error",
    )))?;

    // Try to send more (these should be ignored by subjects since they're closed)
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::animal_dog())))?;

    // Assert
    assert!(matches!(
        persons.unwrap_next(500).await,
        StreamItem::Error(_)
    ));

    assert!(matches!(
        non_persons.unwrap_next(500).await,
        StreamItem::Error(_)
    ));

    // Both ended after error
    persons.assert_ended(500).await;
    non_persons.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_partition_mixed_values_and_error() -> Result<()> {
    // Arrange - partition by type (Person vs others)
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let Partitioned {
        matching: mut persons,
        non_matching: mut non_persons,
    } = stream.partition(|data| matches!(data, TestData::Person(_)));

    // Act - send mixed partition values then error
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?; // person
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::animal_dog())))?; // non-person
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?; // person
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "mid-stream error",
    )))?;
    // These won't be received due to error termination
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::animal_spider())))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(persons.unwrap_next(500).await)).value(),
        &TestData::person_alice()
    );
    assert_eq!(
        unwrap_value(Some(non_persons.unwrap_next(500).await)).value(),
        &TestData::animal_dog()
    );
    assert_eq!(
        unwrap_value(Some(persons.unwrap_next(500).await)).value(),
        &TestData::person_bob()
    );

    // Error arrives on both streams
    assert!(matches!(
        persons.unwrap_next(500).await,
        StreamItem::Error(_)
    ));

    assert!(matches!(
        non_persons.unwrap_next(500).await,
        StreamItem::Error(_)
    ));

    // Streams should be ended
    persons.assert_ended(500).await;
    non_persons.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_partition_multiple_types_complex() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let Partitioned {
        matching: mut valid,
        non_matching: mut _invalid,
    } = stream.partition(|data| match data {
        TestData::Person(p) => p.age >= 18 && !p.name.is_empty(),
        TestData::Animal(a) => a.legs > 0,
        TestData::Plant(p) => p.height > 0,
    });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?; // valid (age 30)
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?; // valid (4 legs)
    tx.unbounded_send(Sequenced::new(TestData::plant_rose()))?; // valid (height > 0)
    tx.unbounded_send(Sequenced::new(TestData::person_dave()))?; // valid (age 28)

    // Assert
    assert_eq!(
        unwrap_value(Some(valid.unwrap_next(500).await)).value(),
        &TestData::person_alice()
    );
    assert_eq!(
        unwrap_value(Some(valid.unwrap_next(500).await)).value(),
        &TestData::animal_dog()
    );
    assert_eq!(
        unwrap_value(Some(valid.unwrap_next(500).await)).value(),
        &TestData::plant_rose()
    );
    assert_eq!(
        unwrap_value(Some(valid.unwrap_next(500).await)).value(),
        &TestData::person_dave()
    );

    Ok(())
}

#[tokio::test]
async fn test_partition_plant_height_threshold() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let height_threshold = 100;
    let Partitioned {
        matching: mut tall_plants,
        non_matching: mut short_plants,
    } = stream.partition(move |data| match data {
        TestData::Plant(p) => p.height >= height_threshold,
        _ => false,
    });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::plant_rose()))?; // height 15 - short
    tx.unbounded_send(Sequenced::new(TestData::plant_sunflower()))?; // height 180 - tall
    tx.unbounded_send(Sequenced::new(TestData::plant_fern()))?; // height 150 - tall

    // Assert
    assert_eq!(
        unwrap_value(Some(short_plants.unwrap_next(500).await)).value(),
        &TestData::plant_rose()
    );
    assert_eq!(
        unwrap_value(Some(tall_plants.unwrap_next(500).await)).value(),
        &TestData::plant_sunflower()
    );
    assert_eq!(
        unwrap_value(Some(tall_plants.unwrap_next(500).await)).value(),
        &TestData::plant_fern()
    );

    Ok(())
}

#[tokio::test]
async fn test_partition_preserves_temporal_order() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let Partitioned {
        matching: mut adults,
        non_matching: mut young,
    } = stream.partition(|data| match data {
        TestData::Person(p) => p.age >= 30,
        _ => false,
    });

    // Act
    tx.unbounded_send((TestData::person_bob(), 1).into())?; // age 30, adult, seq 1
    tx.unbounded_send((TestData::person_alice(), 2).into())?; // age 25, young, seq 2
    tx.unbounded_send((TestData::person_charlie(), 3).into())?; // age 35, adult, seq 3
    tx.unbounded_send((TestData::person_dave(), 4).into())?; // age 28, young, seq 4

    // Assert
    assert_eq!(
        *unwrap_value(Some(adults.unwrap_next(500).await)).value(),
        TestData::person_bob()
    );
    assert_eq!(
        *unwrap_value(Some(young.unwrap_next(500).await)).value(),
        TestData::person_alice()
    );
    assert_eq!(
        *unwrap_value(Some(adults.unwrap_next(500).await)).value(),
        TestData::person_charlie()
    );
    assert_eq!(
        *unwrap_value(Some(young.unwrap_next(500).await)).value(),
        TestData::person_dave()
    );

    Ok(())
}

#[tokio::test]
async fn test_partition_propagates_error_to_both_streams() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let Partitioned {
        matching: mut persons,
        non_matching: mut non_persons,
    } = stream.partition(|data| matches!(data, TestData::Person(_)));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("test error")))?;

    // Assert
    assert!(matches!(
        persons.unwrap_next(500).await,
        StreamItem::Error(_)
    ));

    assert!(matches!(
        non_persons.unwrap_next(500).await,
        StreamItem::Error(_)
    ));

    persons.assert_ended(500).await;
    non_persons.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_partition_share_then_combine_latest() -> Result<()> {
    // Arrange
    let (tx, rx) = test_channel();
    let shared = rx.share();

    let sub1 = shared.subscribe().unwrap();
    let Partitioned {
        matching: persons1,
        non_matching: _non_persons1,
    } = sub1.partition(|data| matches!(data, TestData::Person(_)));

    let sub2 = shared.subscribe().unwrap();
    let animals2 = sub2.filter_ordered(|data| matches!(data, TestData::Animal(_)));

    let mut combined = persons1.combine_latest(vec![animals2], |_| true);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(combined.unwrap_next(500).await))
            .clone()
            .into_inner()
            .values(),
        [TestData::person_alice(), TestData::animal_dog()]
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(combined.unwrap_next(500).await))
            .clone()
            .into_inner()
            .values(),
        [TestData::person_bob(), TestData::animal_dog()]
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(combined.unwrap_next(500).await))
            .clone()
            .into_inner()
            .values(),
        [TestData::person_bob(), TestData::animal_cat()]
    );

    Ok(())
}

#[tokio::test]
async fn test_partition_then_combine_latest() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let Partitioned {
        matching: persons,
        non_matching: animals,
    } = stream.partition(|data| matches!(data, TestData::Person(_)));

    let mut combined = persons.combine_latest(vec![animals], |_| true);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(combined.unwrap_next(500).await))
            .into_inner()
            .values(),
        &[TestData::person_alice(), TestData::animal_dog()]
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(combined.unwrap_next(500).await))
            .into_inner()
            .values(),
        &[TestData::person_bob(), TestData::animal_dog()]
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(combined.unwrap_next(500).await))
            .into_inner()
            .values(),
        &[TestData::person_bob(), TestData::animal_cat()]
    );

    Ok(())
}

#[tokio::test]
async fn test_partition_then_combine_with_previous() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let Partitioned {
        matching: persons,
        non_matching: animals,
    } = stream.partition(|data| matches!(data, TestData::Person(_)));

    let mut persons_with_prev = persons.combine_with_previous();
    let mut animals_with_prev = animals.combine_with_previous();

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;

    let item1 = unwrap_value(Some(persons_with_prev.unwrap_next(500).await));

    // Assert
    assert!(*item1.current().value() == TestData::person_alice() && item1.previous().is_none());

    // Act
    let item2 = unwrap_value(Some(animals_with_prev.unwrap_next(500).await));

    // Assert
    assert!(*item2.current().value() == TestData::animal_dog() && item2.previous().is_none());

    // Act
    let item3 = unwrap_value(Some(persons_with_prev.unwrap_next(500).await));

    // Assert
    assert!(
        *item3.current().value() == TestData::person_bob()
            && *item3.previous().unwrap().value() == TestData::person_alice()
    );

    // Act
    let item4 = unwrap_value(Some(animals_with_prev.unwrap_next(500).await));

    // Assert
    assert!(
        *item4.current().value() == TestData::animal_cat()
            && *item4.previous().unwrap().value() == TestData::animal_dog()
    );

    Ok(())
}

#[tokio::test]
async fn test_partition_then_distinct_until_changed() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let Partitioned {
        matching: persons,
        non_matching: animals,
    } = stream.partition(|data| matches!(data, TestData::Person(_)));

    let mut persons_distinct = persons.distinct_until_changed();
    let mut animals_distinct = animals.distinct_until_changed();

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(persons_distinct.unwrap_next(500).await)).value(),
        &TestData::person_alice()
    );
    assert_eq!(
        unwrap_value(Some(animals_distinct.unwrap_next(500).await)).value(),
        &TestData::animal_dog()
    );
    assert_eq!(
        unwrap_value(Some(persons_distinct.unwrap_next(500).await)).value(),
        &TestData::person_bob()
    );
    assert_eq!(
        unwrap_value(Some(animals_distinct.unwrap_next(500).await)).value(),
        &TestData::animal_cat()
    );

    Ok(())
}

#[tokio::test]
async fn test_partition_then_filter_ordered() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let Partitioned {
        matching: persons,
        non_matching: non_persons,
    } = stream.partition(|data| matches!(data, TestData::Person(_)));

    let mut older_persons = persons.filter_ordered(|data| match data {
        TestData::Person(p) => p.age > 25,
        _ => false,
    });

    let mut animals = non_persons.filter_ordered(|data| matches!(data, TestData::Animal(_)));

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    tx.unbounded_send(Sequenced::new(TestData::plant_rose()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(older_persons.unwrap_next(500).await)).value(),
        &TestData::person_bob()
    );
    assert_eq!(
        unwrap_value(Some(animals.unwrap_next(500).await)).value(),
        &TestData::animal_dog()
    );
    assert_eq!(
        unwrap_value(Some(older_persons.unwrap_next(500).await)).value(),
        &TestData::person_charlie()
    );

    Ok(())
}

#[tokio::test]
async fn test_partition_then_filter_ordered_error_propagation() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let Partitioned {
        matching: persons,
        non_matching: animals,
    } = stream.partition(|data| matches!(data, TestData::Person(_)));

    let mut filtered_persons = persons.filter_ordered(|data| match data {
        TestData::Person(p) => p.age > 20,
        _ => false,
    });
    let mut filtered_animals = animals.filter_ordered(|data| match data {
        TestData::Animal(a) => a.legs > 2,
        _ => false,
    });

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::animal_dog())))?;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("test error")))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(filtered_persons.unwrap_next(500).await)).value(),
        &TestData::person_alice()
    );
    assert_eq!(
        unwrap_value(Some(filtered_animals.unwrap_next(500).await)).value(),
        &TestData::animal_dog()
    );
    assert!(matches!(
        filtered_persons.unwrap_next(500).await,
        StreamItem::Error(_)
    ));
    assert!(matches!(
        filtered_animals.unwrap_next(500).await,
        StreamItem::Error(_)
    ));

    Ok(())
}

#[tokio::test]
async fn test_partition_then_map_ordered() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let Partitioned {
        matching: persons,
        non_matching: animals,
    } = stream.partition(|data| matches!(data, TestData::Person(_)));

    let mut person_names = persons.map_ordered(|s: Sequenced<TestData>| match s.into_inner() {
        TestData::Person(p) => Sequenced::new(p.name),
        _ => Sequenced::new(String::new()),
    });

    let mut animal_species = animals.map_ordered(|s: Sequenced<TestData>| match s.into_inner() {
        TestData::Animal(a) => Sequenced::new(a.species),
        _ => Sequenced::new(String::new()),
    });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(person_names.unwrap_next(500).await)).into_inner(),
        "Alice"
    );
    assert_eq!(
        unwrap_value(Some(animal_species.unwrap_next(500).await)).into_inner(),
        "Dog"
    );
    assert_eq!(
        unwrap_value(Some(person_names.unwrap_next(500).await)).into_inner(),
        "Bob"
    );
    assert_eq!(
        unwrap_value(Some(animal_species.unwrap_next(500).await)).into_inner(),
        "Cat"
    );

    Ok(())
}

#[tokio::test]
async fn test_partition_then_map_ordered_error_propagation() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let Partitioned {
        matching: persons,
        non_matching: animals,
    } = stream.partition(|data| matches!(data, TestData::Person(_)));

    let mut person_names = persons.map_ordered(|s: Sequenced<TestData>| match s.into_inner() {
        TestData::Person(p) => Sequenced::new(p.name),
        _ => Sequenced::new(String::new()),
    });
    let mut animal_species = animals.map_ordered(|s: Sequenced<TestData>| match s.into_inner() {
        TestData::Animal(a) => Sequenced::new(a.species),
        _ => Sequenced::new(String::new()),
    });

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::animal_dog())))?;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("map error")))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(person_names.unwrap_next(500).await)).into_inner(),
        "Alice"
    );
    assert_eq!(
        unwrap_value(Some(animal_species.unwrap_next(500).await)).into_inner(),
        "Dog"
    );
    assert!(matches!(
        person_names.unwrap_next(500).await,
        StreamItem::Error(_)
    ));
    assert!(matches!(
        animal_species.unwrap_next(500).await,
        StreamItem::Error(_)
    ));

    Ok(())
}

#[tokio::test]
async fn test_partition_then_ordered_merge() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let Partitioned {
        matching: persons,
        non_matching: non_persons,
    } = stream.partition(|data| matches!(data, TestData::Person(_)));

    let mut merged = persons.ordered_merge(vec![non_persons]);

    // Act
    tx.unbounded_send((TestData::person_alice(), 1).into())?;
    tx.unbounded_send((TestData::animal_dog(), 2).into())?;
    tx.unbounded_send((TestData::person_bob(), 3).into())?;
    tx.unbounded_send((TestData::animal_cat(), 4).into())?;
    drop(tx);

    // Assert
    assert_eq!(
        unwrap_value(Some(merged.unwrap_next(500).await)).into_inner(),
        TestData::person_alice()
    );
    assert_eq!(
        unwrap_value(Some(merged.unwrap_next(500).await)).into_inner(),
        TestData::animal_dog()
    );
    assert_eq!(
        unwrap_value(Some(merged.unwrap_next(500).await)).into_inner(),
        TestData::person_bob()
    );
    assert_eq!(
        unwrap_value(Some(merged.unwrap_next(500).await)).into_inner(),
        TestData::animal_cat()
    );

    Ok(())
}

#[tokio::test]
async fn test_partition_then_scan_ordered() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let Partitioned {
        matching: persons,
        non_matching: animals,
    } = stream.partition(|data| matches!(data, TestData::Person(_)));

    let mut age_sum = persons.scan_ordered(0u32, |acc: &mut u32, data: &TestData| {
        if let TestData::Person(p) = data {
            *acc += p.age;
        }
        *acc
    });

    let mut legs_sum = animals.scan_ordered(0u32, |acc: &mut u32, data: &TestData| {
        if let TestData::Animal(a) = data {
            *acc += a.legs;
        }
        *acc
    });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_bird()))?;

    // Assert
    assert_eq!(
        unwrap_value::<Sequenced<u32>>(Some(age_sum.unwrap_next(500).await)).into_inner(),
        25
    );
    assert_eq!(
        unwrap_value::<Sequenced<u32>>(Some(legs_sum.unwrap_next(500).await)).into_inner(),
        4
    );
    assert_eq!(
        unwrap_value(Some(age_sum.unwrap_next(500).await)).into_inner(),
        55
    );
    assert_eq!(
        unwrap_value(Some(legs_sum.unwrap_next(500).await)).into_inner(),
        6
    );

    Ok(())
}

#[tokio::test]
async fn test_partition_then_scan_ordered_error_propagation() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let Partitioned {
        matching: persons,
        non_matching: animals,
    } = stream.partition(|data| matches!(data, TestData::Person(_)));

    let mut age_sum = persons.scan_ordered(0u32, |acc: &mut u32, data: &TestData| {
        if let TestData::Person(p) = data {
            *acc += p.age;
        }
        *acc
    });
    let mut legs_sum = animals.scan_ordered(0u32, |acc: &mut u32, data: &TestData| {
        if let TestData::Animal(a) = data {
            *acc += a.legs;
        }
        *acc
    });

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?; // age 25
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::animal_dog())))?; // 4 legs
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("scan error")))?;

    // Assert
    assert_eq!(
        unwrap_value::<Sequenced<u32>>(Some(age_sum.unwrap_next(500).await)).into_inner(),
        25
    );
    assert_eq!(
        unwrap_value::<Sequenced<u32>>(Some(legs_sum.unwrap_next(500).await)).into_inner(),
        4
    );
    assert!(matches!(
        age_sum.unwrap_next(500).await,
        StreamItem::Error(_)
    ));
    assert!(matches!(
        legs_sum.unwrap_next(500).await,
        StreamItem::Error(_)
    ));

    Ok(())
}

#[tokio::test]
async fn test_partition_then_skip_items() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let Partitioned {
        matching: persons,
        non_matching: animals,
    } = stream.partition(|data| matches!(data, TestData::Person(_)));

    let mut persons_skip1 = persons.skip_items(1);
    let mut animals_skip1 = animals.skip_items(1);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(persons_skip1.unwrap_next(500).await)).value(),
        &TestData::person_bob()
    );
    assert_eq!(
        unwrap_value(Some(animals_skip1.unwrap_next(500).await)).value(),
        &TestData::animal_cat()
    );
    assert_eq!(
        unwrap_value(Some(persons_skip1.unwrap_next(500).await)).value(),
        &TestData::person_charlie()
    );

    Ok(())
}

#[tokio::test]
async fn test_partition_then_take_items() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let Partitioned {
        matching: persons,
        non_matching: animals,
    } = stream.partition(|data| matches!(data, TestData::Person(_)));

    let mut persons_take2 = persons.take_items(2);
    let mut animals_take1 = animals.take_items(1);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(animals_take1.unwrap_next(500).await)).value(),
        &TestData::animal_dog()
    );
    animals_take1.assert_ended(500).await;
    assert_eq!(
        unwrap_value(Some(persons_take2.unwrap_next(500).await)).value(),
        &TestData::person_alice()
    );
    assert_eq!(
        unwrap_value(Some(persons_take2.unwrap_next(500).await)).value(),
        &TestData::person_bob()
    );
    persons_take2.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_partition_then_with_latest_from() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let Partitioned {
        matching: persons,
        non_matching: animals,
    } = stream.partition(|data| matches!(data, TestData::Person(_)));

    let mut person_with_animal = persons
        .with_latest_from(animals, |state: &CombinedState<TestData, u64>| {
            state.clone()
        });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(person_with_animal.unwrap_next(500).await))
            .clone()
            .into_inner()
            .values(),
        [TestData::person_alice(), TestData::animal_dog()]
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;

    // Assert
    person_with_animal.assert_no_element_emitted(100).await;

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(person_with_animal.unwrap_next(500).await))
            .clone()
            .into_inner()
            .values(),
        [TestData::person_bob(), TestData::animal_cat()]
    );

    Ok(())
}

#[tokio::test]
async fn test_partition_with_subject_and_filter() -> Result<()> {
    // Arrange
    let subject: FluxionSubject<Sequenced<TestData>> = FluxionSubject::new();
    let stream = subject.subscribe().unwrap();
    let Partitioned {
        matching: persons,
        non_matching: animals,
    } = stream.partition(|data| matches!(data, TestData::Person(_)));

    let mut older_persons = persons.filter_ordered(|data| match data {
        TestData::Person(p) => p.age > 30,
        _ => false,
    });

    let mut four_legged = animals.filter_ordered(|data| match data {
        TestData::Animal(a) => a.legs >= 4,
        _ => false,
    });

    // Act
    subject.send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;
    subject.send(StreamItem::Value(Sequenced::new(TestData::animal_bird())))?;
    subject.send(StreamItem::Value(
        Sequenced::new(TestData::person_charlie()),
    ))?;
    subject.send(StreamItem::Value(Sequenced::new(TestData::animal_dog())))?;
    subject.send(StreamItem::Value(Sequenced::new(TestData::person_diane())))?;
    subject.send(StreamItem::Value(Sequenced::new(TestData::animal_spider())))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(older_persons.unwrap_next(500).await)).value(),
        &TestData::person_charlie()
    );
    assert_eq!(
        unwrap_value(Some(four_legged.unwrap_next(500).await)).value(),
        &TestData::animal_dog()
    );
    assert_eq!(
        unwrap_value(Some(older_persons.unwrap_next(500).await)).value(),
        &TestData::person_diane()
    );
    assert_eq!(
        unwrap_value(Some(four_legged.unwrap_next(500).await)).value(),
        &TestData::animal_spider()
    );

    Ok(())
}

#[tokio::test]
async fn test_share_then_partition() -> Result<()> {
    // Arrange
    let (tx, rx) = test_channel();
    let shared = rx.share();

    let sub1 = shared.subscribe().unwrap();
    let Partitioned {
        matching: mut adults1,
        non_matching: mut young1,
    } = sub1.partition(|data| match data {
        TestData::Person(p) => p.age >= 30,
        _ => false,
    });

    let sub2 = shared.subscribe().unwrap();
    let Partitioned {
        matching: mut persons2,
        non_matching: _non_persons2,
    } = sub2.partition(|data| matches!(data, TestData::Person(_)));

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(young1.unwrap_next(500).await)).value(),
        &TestData::person_alice()
    );
    assert_eq!(
        unwrap_value(Some(persons2.unwrap_next(500).await)).value(),
        &TestData::person_alice()
    );
    assert_eq!(
        unwrap_value(Some(adults1.unwrap_next(500).await)).value(),
        &TestData::person_charlie()
    );

    Ok(())
}

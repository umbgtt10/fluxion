// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::fluxion_subject::FluxionSubject;
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::stream::combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::stream::ordered_merge::ordered_stream_ext::OrderedStreamExt;
use fluxion_rx::stream::start_with::start_with_ext::StartWithExt;
use fluxion_rx::stream::take_items::take_items_ext::TakeItemsExt;
use fluxion_rx::stream::with_previous::WithPrevious;
use fluxion_test_utils::helpers::{test_channel, test_channel_with_errors, unwrap_value};
use fluxion_test_utils::sequenced::Sequenced;
use fluxion_test_utils::test_data::TestData;
use fluxion_test_utils::test_stream_ext::TestStreamExt;

#[tokio::test]
async fn subject_start_with_take_items_preserves_temporal_merge() -> Result<()> {
    // Arrange
    let plants: FluxionSubject<Sequenced<TestData>> = FluxionSubject::new();
    let (animal_tx, animal_rx) = test_channel::<Sequenced<TestData>>();

    let mut merged = plants
        .subscribe()
        .unwrap()
        .start_with(vec![
            StreamItem::Value(Sequenced::with_timestamp(TestData::plant_rose(), 1)),
            StreamItem::Value(Sequenced::with_timestamp(TestData::plant_sunflower(), 2)),
        ])
        .ordered_merge(vec![animal_rx])
        .take_items(3);

    // Act
    animal_tx.unbounded_send(Sequenced::with_timestamp(TestData::animal_dog(), 3))?;

    // Assert
    assert!(
        matches!(merged.unwrap_next(200).await.unwrap().into_inner(), TestData::Plant(ref p) if p.species == "Rose")
    );

    assert!(
        matches!(merged.unwrap_next(200).await.unwrap().into_inner(), TestData::Plant(ref p) if p.species == "Sunflower")
    );

    assert!(
        matches!(merged.unwrap_next(200).await.unwrap().into_inner(), TestData::Animal(ref a) if a.species == "Dog")
    );
    Ok(())
}

#[tokio::test]
async fn test_combine_with_previous_start_with() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();

    let initial = vec![
        StreamItem::Value(WithPrevious::new(
            None,
            Sequenced::new(TestData::person_alice()),
        )),
        StreamItem::Value(WithPrevious::new(
            Some(Sequenced::new(TestData::person_alice())),
            Sequenced::new(TestData::person_bob()),
        )),
    ];

    let mut result = stream.combine_with_previous().start_with(initial);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_dave()))?;

    // Assert
    let item1 = result.unwrap_next(100).await.unwrap();
    assert!(item1.previous().is_none() && *item1.current().value() == TestData::person_alice());

    let item2 = result.unwrap_next(100).await.unwrap();
    assert!(
        item2.previous().map(|p| p.value().clone()) == Some(TestData::person_alice())
            && *item2.current().value() == TestData::person_bob()
    );

    let item3 = result.unwrap_next(100).await.unwrap();
    assert!(item3.previous().is_none() && *item3.current().value() == TestData::person_charlie());

    let item4 = result.unwrap_next(100).await.unwrap();
    assert!(
        item4.previous().map(|p| p.value().clone()) == Some(TestData::person_charlie())
            && *item4.current().value() == TestData::person_dave()
    );

    Ok(())
}

#[tokio::test]
async fn test_map_ordered_then_start_with_propagates_error() -> Result<()> {
    // Arrange & Act
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut result = stream
        .map_ordered(|x| x)
        .start_with(vec![StreamItem::Value(Sequenced::new(
            TestData::person_bob(),
        ))]);

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(val) if val.clone().into_inner() == TestData::person_bob()
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(val) if val.clone().into_inner() == TestData::person_alice()
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Map error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_then_start_with() -> Result<()> {
    // Arrange & Act
    let (s1_tx, s1_rx) = test_channel::<Sequenced<TestData>>();
    let (s2_tx, s2_rx) = test_channel::<Sequenced<TestData>>();

    let initial_values = vec![
        StreamItem::Value(Sequenced::new(TestData::person_alice())),
        StreamItem::Value(Sequenced::new(TestData::person_bob())),
    ];

    let mut stream = s1_rx.ordered_merge(vec![s2_rx]).start_with(initial_values);

    // Assert
    assert_eq!(
        *unwrap_value(Some(stream.unwrap_next(500).await)).value(),
        TestData::person_alice()
    );
    assert_eq!(
        *unwrap_value(Some(stream.unwrap_next(500).await)).value(),
        TestData::person_bob()
    );

    // Act
    s1_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(stream.unwrap_next(500).await)).value(),
        TestData::person_charlie()
    );

    // Act
    s2_tx.unbounded_send(Sequenced::new(TestData::person_dave()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(stream.unwrap_next(500).await)).value(),
        TestData::person_dave()
    );

    Ok(())
}

#[tokio::test]
async fn test_start_with_empty_initial_values() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<_>>();

    let initial = vec![];
    let mut result = stream.start_with(initial);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    drop(tx);

    // Assert
    assert_eq!(
        result.unwrap_next(100).await.unwrap().into_inner(),
        TestData::person_alice()
    );

    result.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_start_with_prepends_initial_values() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<_>>();

    let initial = vec![
        Sequenced::new(TestData::person_alice()),
        Sequenced::new(TestData::person_bob()),
    ];

    // Act
    let mut result = stream.start_with(initial.into_iter().map(StreamItem::Value).collect());

    // Assert
    assert_eq!(
        result.unwrap_next(100).await.unwrap().into_inner(),
        TestData::person_alice()
    );
    assert_eq!(
        result.unwrap_next(100).await.unwrap().into_inner(),
        TestData::person_bob()
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    assert_eq!(
        result.unwrap_next(100).await.unwrap().into_inner(),
        TestData::person_charlie()
    );

    Ok(())
}

#[tokio::test]
async fn test_start_with_propagates_errors_from_initial_values() -> Result<()> {
    // Arrange
    let (_tx, stream) = test_channel_with_errors::<Sequenced<i32>>();

    let initial = vec![
        StreamItem::Value(Sequenced::new(1)),
        StreamItem::Error(FluxionError::stream_error("initial error")),
        StreamItem::Value(Sequenced::new(2)),
    ];

    let mut result = stream.start_with(initial);

    // Act
    let item1 = result.unwrap_next(100).await;

    // Assert
    assert!(matches!(item1, StreamItem::Value(_)));

    // Act
    let item2 = result.unwrap_next(100).await;

    // Assert
    assert!(matches!(item2, StreamItem::Error(_)));

    // Act
    let item3 = result.unwrap_next(100).await;

    // Assert
    assert!(matches!(item3, StreamItem::Value(_)));

    Ok(())
}

#[tokio::test]
async fn test_start_with_propagates_errors_from_source_stream() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();

    let initial = vec![StreamItem::Value(Sequenced::new(1))];

    let mut result = stream.start_with(initial);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(2)))?;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "source error",
    )))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::new(3)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    Ok(())
}

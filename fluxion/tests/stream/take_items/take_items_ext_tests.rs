// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::stream::combined_state::CombinedState;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::stream::skip_items::skip_items_ext::SkipItemsExt;
use fluxion_rx::stream::start_with::start_with_ext::StartWithExt;
use fluxion_rx::stream::take_items::take_items_ext::TakeItemsExt;
use fluxion_rx::stream::with_latest_from::with_latest_from_ext::WithLatestFromExt;
use fluxion_test_utils::helpers::{test_channel, test_channel_with_errors, unwrap_value};
use fluxion_test_utils::sequenced::Sequenced;
use fluxion_test_utils::test_data::TestData;
use fluxion_test_utils::test_stream_ext::TestStreamExt;

#[tokio::test]
async fn test_map_ordered_then_take_items() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();

    let mut result = stream
        .map_ordered(|item| {
            let name = match item.into_inner() {
                TestData::Person(p) => p.name,
                TestData::Animal(a) => a.species,
                TestData::Plant(p) => p.species,
            };
            Sequenced::new(name)
        })
        .take_items(3);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_dave()))?;

    // Assert
    assert_eq!(result.unwrap_next(100).await.unwrap().into_inner(), "Alice");
    assert_eq!(result.unwrap_next(100).await.unwrap().into_inner(), "Bob");
    assert_eq!(
        result.unwrap_next(100).await.unwrap().into_inner(),
        "Charlie"
    );
    result.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_map_ordered_then_take_items_propagates_error() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut result = stream.map_ordered(|x| x).take_items(2);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Value(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Map error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;

    // Assert
    result.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_skip_items_then_take_items() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<_>>();

    let mut result = stream.skip_items(2).take_items(2);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_dave()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        result.unwrap_next(100).await.unwrap().into_inner(),
        TestData::person_charlie()
    );
    assert_eq!(
        result.unwrap_next(100).await.unwrap().into_inner(),
        TestData::person_dave()
    );
    result.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_start_with_skip_items_take_items() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<_>>();

    let initial = vec![
        StreamItem::Value(Sequenced::new(TestData::person_alice())),
        StreamItem::Value(Sequenced::new(TestData::person_dave())),
    ];

    let mut result = stream.start_with(initial).skip_items(1).take_items(4);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_diane()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        result.unwrap_next(100).await.unwrap().into_inner(),
        TestData::person_dave()
    );
    assert_eq!(
        result.unwrap_next(100).await.unwrap().into_inner(),
        TestData::person_bob()
    );
    assert_eq!(
        result.unwrap_next(100).await.unwrap().into_inner(),
        TestData::person_charlie()
    );
    assert_eq!(
        result.unwrap_next(100).await.unwrap().into_inner(),
        TestData::person_diane()
    );
    result.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_start_with_then_take_items() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<_>>();

    let initial = vec![
        StreamItem::Value(Sequenced::new(TestData::person_alice())),
        StreamItem::Value(Sequenced::new(TestData::person_bob())),
    ];

    let mut result = stream.start_with(initial).take_items(3);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_dave()))?;

    // Assert
    assert_eq!(
        result.unwrap_next(100).await.unwrap().into_inner(),
        TestData::person_alice()
    );
    assert_eq!(
        result.unwrap_next(100).await.unwrap().into_inner(),
        TestData::person_bob()
    );
    assert_eq!(
        result.unwrap_next(100).await.unwrap().into_inner(),
        TestData::person_charlie()
    );
    result.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_take_counts_errors_as_items() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.take_items(2);

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error1")))?;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error2")))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::new(1)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));
    result.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_take_limits_items() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<_>>();
    let mut result = stream.take_items(2);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    assert_eq!(
        result.unwrap_next(100).await.unwrap().into_inner(),
        TestData::person_alice()
    );

    assert_eq!(
        result.unwrap_next(100).await.unwrap().into_inner(),
        TestData::person_bob()
    );

    result.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_take_propagates_errors() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.take_items(3);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(1)))?;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error")))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::new(2)))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::new(3)))?;

    // Assert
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
    result.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_take_zero_items() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<_>>();
    let mut result = stream.take_items(0);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    result.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_with_latest_from_then_take_items() -> Result<()> {
    // Arrange
    let (primary_tx, primary_rx) = test_channel::<Sequenced<TestData>>();
    let (secondary_tx, secondary_rx) = test_channel::<Sequenced<TestData>>();

    let mut stream = primary_rx
        .with_latest_from(
            secondary_rx,
            |state: &CombinedState<TestData, u64>| -> Sequenced<String> {
                let values = state.values();
                let p_name = match &values[0] {
                    TestData::Person(p) => p.name.clone(),
                    _ => "Unknown".to_string(),
                };
                let s_name = match &values[1] {
                    TestData::Animal(a) => a.species.clone(),
                    _ => "Unknown".to_string(),
                };
                Sequenced::new(format!("{} with {}", p_name, s_name))
            },
        )
        .take_items(2);

    // Act
    secondary_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    primary_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(stream.unwrap_next(500).await)).value(),
        "Alice with Dog"
    );

    // Act
    primary_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(stream.unwrap_next(500).await)).value(),
        "Bob with Dog"
    );

    // Act
    primary_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    stream.assert_ended(100).await;

    Ok(())
}

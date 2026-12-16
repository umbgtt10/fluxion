// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::fluxion_mutex::Mutex;
use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::runtime::mutex_like::MutexLike;
use fluxion_rx::stream::combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt;
use fluxion_rx::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::stream::tap::tap_ext::TapExt;
use fluxion_rx::stream::window_by_count::window_by_count_ext::WindowByCountExt;
use fluxion_test_utils::helpers::{test_channel, test_channel_with_errors, unwrap_value};
use fluxion_test_utils::sequenced::Sequenced;
use fluxion_test_utils::test_data::TestData;
use fluxion_test_utils::test_stream_ext::TestStreamExt;
use std::sync::Arc;

#[tokio::test]
async fn test_chained_window_by_count_propagates_error() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream
        .window_by_count::<Sequenced<Vec<TestData>>>(2)
        .window_by_count::<Sequenced<Vec<Vec<TestData>>>>(2);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("chain error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::animal_dog())))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::animal_cat())))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::plant_rose())))?;
    tx.unbounded_send(StreamItem::Value(
        Sequenced::new(TestData::person_charlie()),
    ))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        vec![
            vec![TestData::animal_dog(), TestData::animal_cat()],
            vec![TestData::plant_rose(), TestData::person_charlie()]
        ]
    );

    Ok(())
}

#[tokio::test]
async fn test_filter_ordered_then_window_by_count() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream
        .filter_ordered(|x: &TestData| matches!(x, TestData::Person(_)))
        .window_by_count::<Sequenced<Vec<TestData>>>(2);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::plant_rose()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        vec![TestData::person_alice(), TestData::person_bob()]
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        vec![TestData::person_charlie(), TestData::person_alice()]
    );

    Ok(())
}

#[tokio::test]
async fn test_filter_ordered_then_window_by_count_propagates_error() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream
        .filter_ordered(|x: &TestData| matches!(x, TestData::Person(_)))
        .window_by_count::<Sequenced<Vec<TestData>>>(2);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "filter error",
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?;
    tx.unbounded_send(StreamItem::Value(
        Sequenced::new(TestData::person_charlie()),
    ))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        vec![TestData::person_bob(), TestData::person_charlie()]
    );

    Ok(())
}

#[tokio::test]
async fn test_map_ordered_identity_then_window_by_count_propagates_error() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream
        .map_ordered(|x: Sequenced<TestData>| x)
        .window_by_count::<Sequenced<Vec<TestData>>>(2);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("map error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::animal_dog())))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        vec![TestData::person_bob(), TestData::animal_dog()]
    );

    Ok(())
}

#[tokio::test]
async fn test_map_ordered_then_window_by_count() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream
        .map_ordered(|x: Sequenced<TestData>| {
            Sequenced::with_timestamp(TestData::person_alice(), x.timestamp())
        })
        .window_by_count::<Sequenced<Vec<TestData>>>(2);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        vec![TestData::person_alice(), TestData::person_alice()]
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::plant_rose()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        vec![TestData::person_alice(), TestData::person_alice()]
    );

    Ok(())
}

#[tokio::test]
async fn test_map_ordered_then_window_by_count_propagates_error() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream
        .map_ordered(|x: Sequenced<TestData>| {
            Sequenced::with_timestamp(TestData::person_alice(), x.timestamp())
        })
        .window_by_count::<Sequenced<Vec<TestData>>>(2);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("map error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::animal_dog())))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::animal_cat())))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        vec![TestData::person_alice(), TestData::person_alice()]
    );

    Ok(())
}

#[tokio::test]
async fn test_window_by_count_chain_different_sizes() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream
        .window_by_count::<Sequenced<Vec<TestData>>>(2)
        .window_by_count::<Sequenced<Vec<Vec<TestData>>>>(2);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        vec![
            vec![TestData::person_alice(), TestData::person_bob()],
            vec![TestData::animal_dog(), TestData::animal_cat()]
        ]
    );

    Ok(())
}

#[tokio::test]
async fn test_window_by_count_continues_after_error() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.window_by_count::<Sequenced<Vec<TestData>>>(2);

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("test error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        vec![TestData::person_alice(), TestData::person_bob()]
    );

    Ok(())
}

#[tokio::test]
async fn test_window_by_count_error_at_window_boundary() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.window_by_count::<Sequenced<Vec<TestData>>>(2);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        vec![TestData::person_alice(), TestData::person_bob()]
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "boundary error",
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::animal_dog())))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::animal_cat())))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        vec![TestData::animal_dog(), TestData::animal_cat()]
    );

    Ok(())
}

#[tokio::test]
async fn test_window_by_count_error_clears_partial_window() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.window_by_count::<Sequenced<Vec<TestData>>>(3);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("test error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::animal_dog())))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::animal_cat())))?;
    tx.unbounded_send(StreamItem::Value(
        Sequenced::new(TestData::person_charlie()),
    ))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        vec![
            TestData::animal_dog(),
            TestData::animal_cat(),
            TestData::person_charlie()
        ]
    );

    Ok(())
}

#[tokio::test]
async fn test_window_by_count_error_preserves_error_details() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.window_by_count::<Sequenced<Vec<TestData>>>(2);

    // Act
    let error_message = "specific error message";
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(error_message)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(e) if e.to_string().contains(error_message)
    ));

    Ok(())
}

#[tokio::test]
async fn test_window_by_count_multiple_errors() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.window_by_count::<Sequenced<Vec<TestData>>>(2);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error 1")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error 2")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::animal_dog())))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::animal_cat())))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        vec![TestData::animal_dog(), TestData::animal_cat()]
    );

    Ok(())
}

#[tokio::test]
async fn test_window_by_count_partial_after_error_on_close() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = Box::pin(stream.window_by_count::<Sequenced<Vec<TestData>>>(3));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?;
    drop(tx);

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        vec![TestData::person_alice(), TestData::person_bob()]
    );

    result.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_window_by_count_preserves_timestamp_ordering() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream.window_by_count::<Sequenced<Vec<TestData>>>(2);

    // Act
    tx.unbounded_send(Sequenced::with_timestamp(TestData::person_alice(), 100))?;
    tx.unbounded_send(Sequenced::with_timestamp(TestData::person_bob(), 200))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(result.unwrap_next(100).await)).timestamp(),
        200
    );

    // Act
    tx.unbounded_send(Sequenced::with_timestamp(TestData::animal_dog(), 300))?;
    tx.unbounded_send(Sequenced::with_timestamp(TestData::animal_cat(), 400))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(result.unwrap_next(100).await)).timestamp(),
        400
    );

    Ok(())
}

#[tokio::test]
async fn test_window_by_count_propagates_error() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.window_by_count::<Sequenced<Vec<TestData>>>(3);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("test error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    Ok(())
}

#[tokio::test]
async fn test_window_by_count_stream_ends_after_error() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = Box::pin(stream.window_by_count::<Sequenced<Vec<TestData>>>(3));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("final error")))?;
    drop(tx);

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    result.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_window_by_count_then_filter_ordered() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream
        .window_by_count::<Sequenced<Vec<TestData>>>(2)
        .filter_ordered(|window: &Vec<TestData>| {
            window.iter().any(|d| matches!(d, TestData::Person(_)))
        });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        vec![TestData::person_alice(), TestData::animal_dog()]
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        vec![TestData::person_bob(), TestData::person_charlie()]
    );

    Ok(())
}

#[tokio::test]
async fn test_window_by_count_then_filter_ordered_propagates_error() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream
        .window_by_count::<Sequenced<Vec<TestData>>>(2)
        .filter_ordered(|window: &Vec<TestData>| {
            window.iter().any(|d| matches!(d, TestData::Person(_)))
        });

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::animal_dog())))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::animal_cat())))?; // window [dog, cat], filtered
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::animal_dog())))?; // window [alice, dog], passes

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        vec![TestData::person_alice(), TestData::animal_dog()]
    );

    Ok(())
}

#[tokio::test]
async fn test_window_by_count_then_map_ordered() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream
        .window_by_count::<Sequenced<Vec<TestData>>>(2)
        .map_ordered(|window: Sequenced<Vec<TestData>>| {
            let first = window
                .value()
                .first()
                .cloned()
                .unwrap_or(TestData::person_alice());
            Sequenced::with_timestamp(first, window.timestamp())
        });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        TestData::person_alice()
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        TestData::animal_dog()
    );

    Ok(())
}

#[tokio::test]
async fn test_window_by_count_then_map_ordered_propagates_error() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream
        .window_by_count::<Sequenced<Vec<TestData>>>(2)
        .map_ordered(|window: Sequenced<Vec<TestData>>| {
            let first = window
                .value()
                .first()
                .cloned()
                .unwrap_or(TestData::person_alice());
            Sequenced::with_timestamp(first, window.timestamp())
        });

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        TestData::person_alice()
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "window error",
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::animal_dog())))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::animal_cat())))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        TestData::animal_dog()
    );

    Ok(())
}

#[tokio::test]
async fn test_window_by_count_with_combine_with_previous() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream
        .window_by_count::<Sequenced<Vec<TestData>>>(2)
        .combine_with_previous();

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;

    // Assert
    let first = unwrap_value(Some(result.unwrap_next(100).await));
    assert_eq!(
        (first.current().value().clone(), first.previous().cloned()),
        (vec![TestData::person_alice(), TestData::person_bob()], None)
    );

    let second = unwrap_value(Some(result.unwrap_next(100).await));
    assert_eq!(
        (
            second.current().value().clone(),
            second.previous().map(|p| p.value().clone())
        ),
        (
            vec![TestData::animal_dog(), TestData::animal_cat()],
            Some(vec![TestData::person_alice(), TestData::person_bob()])
        )
    );

    Ok(())
}

#[tokio::test]
async fn test_window_by_count_with_combine_with_previous_propagates_error() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream
        .window_by_count::<Sequenced<Vec<TestData>>>(2)
        .combine_with_previous();

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await))
            .current()
            .value(),
        vec![TestData::person_alice(), TestData::person_bob()]
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::animal_dog())))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::animal_cat())))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await))
            .current()
            .value(),
        vec![TestData::animal_dog(), TestData::animal_cat()]
    );

    Ok(())
}

#[tokio::test]
async fn test_window_by_count_with_map_extracts_first() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream
        .window_by_count::<Sequenced<Vec<TestData>>>(2)
        .map_ordered(|window: Sequenced<Vec<TestData>>| {
            let first = window
                .value()
                .first()
                .cloned()
                .unwrap_or(TestData::person_alice());
            Sequenced::with_timestamp(first, window.timestamp())
        });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        TestData::person_alice()
    );
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        TestData::animal_dog()
    );

    Ok(())
}

#[tokio::test]
async fn test_window_by_count_with_tap() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let tapped_values = Arc::new(Mutex::new(Vec::new()));
    let tapped_clone = Arc::clone(&tapped_values);

    let mut result =
        stream
            .window_by_count::<Sequenced<Vec<TestData>>>(2)
            .tap(move |window: &Vec<TestData>| {
                tapped_clone.lock().push(window.clone());
            });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;

    let _ = result.unwrap_next(100).await;
    let _ = result.unwrap_next(100).await;

    // Assert
    assert_eq!(
        *tapped_values.lock(),
        vec![
            vec![TestData::person_alice(), TestData::person_bob()],
            vec![TestData::animal_dog(), TestData::animal_cat()]
        ]
    );

    Ok(())
}

#[tokio::test]
async fn test_window_by_count_with_test_data_propagates_error() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.window_by_count::<Sequenced<Vec<TestData>>>(2);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "test data error",
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?;
    tx.unbounded_send(StreamItem::Value(
        Sequenced::new(TestData::person_charlie()),
    ))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(100).await)).value(),
        vec![TestData::person_bob(), TestData::person_charlie()]
    );

    Ok(())
}

#[tokio::test]
async fn test_window_emits_complete_windows() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream.window_by_count::<Sequenced<Vec<TestData>>>(2);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        vec![TestData::person_alice(), TestData::person_bob()]
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        vec![TestData::person_charlie(), TestData::animal_dog()]
    );

    Ok(())
}

#[tokio::test]
async fn test_window_emits_partial_on_completion() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream.window_by_count::<Sequenced<Vec<TestData>>>(3);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    drop(tx);

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        vec![TestData::person_alice(), TestData::person_bob()]
    );

    result.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_window_empty_stream_no_output() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream.window_by_count::<Sequenced<Vec<TestData>>>(3);

    // Act
    drop(tx);

    // Assert
    result.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_window_large_size() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream.window_by_count::<Sequenced<Vec<TestData>>>(5);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        vec![
            TestData::person_alice(),
            TestData::person_bob(),
            TestData::person_charlie(),
            TestData::animal_dog(),
            TestData::animal_cat()
        ]
    );

    Ok(())
}

#[tokio::test]
async fn test_window_mixed_types() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream.window_by_count::<Sequenced<Vec<TestData>>>(3);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    tx.unbounded_send(Sequenced::new(TestData::plant_rose()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        vec![
            TestData::person_alice(),
            TestData::animal_dog(),
            TestData::plant_rose()
        ]
    );

    Ok(())
}

#[tokio::test]
async fn test_window_multiple_complete_windows() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = Box::pin(stream.window_by_count::<Sequenced<Vec<TestData>>>(2));

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_cat()))?;
    tx.unbounded_send(Sequenced::new(TestData::plant_rose()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        vec![TestData::person_alice(), TestData::person_bob()]
    );
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        vec![TestData::animal_dog(), TestData::animal_cat()]
    );
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        vec![TestData::plant_rose(), TestData::person_charlie()]
    );

    result.assert_no_element_emitted(100).await;

    Ok(())
}

#[tokio::test]
async fn test_window_no_emission_until_complete() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream.window_by_count::<Sequenced<Vec<TestData>>>(3);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        vec![
            TestData::person_alice(),
            TestData::person_bob(),
            TestData::person_charlie()
        ]
    );

    Ok(())
}

#[tokio::test]
async fn test_window_partial_timestamp_from_last() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream.window_by_count::<Sequenced<Vec<TestData>>>(5);

    // Act
    tx.unbounded_send(Sequenced::with_timestamp(TestData::person_alice(), 100))?;
    tx.unbounded_send(Sequenced::with_timestamp(TestData::person_bob(), 200))?;
    drop(tx);

    // Assert
    let window = result.unwrap_next(500).await.unwrap();
    assert_eq!(window.timestamp(), 200);
    assert_eq!(
        window.into_inner(),
        vec![TestData::person_alice(), TestData::person_bob()]
    );

    Ok(())
}

#[tokio::test]
async fn test_window_size_one() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = Box::pin(stream.window_by_count::<Sequenced<Vec<TestData>>>(1));

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        vec![TestData::person_alice()]
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        vec![TestData::person_bob()]
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        vec![TestData::person_charlie()]
    );

    Ok(())
}

#[tokio::test]
async fn test_window_timestamp_from_last_item() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream.window_by_count::<Sequenced<Vec<TestData>>>(3);

    // Act
    tx.unbounded_send(Sequenced::with_timestamp(TestData::person_alice(), 100))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    tx.unbounded_send(Sequenced::with_timestamp(TestData::person_bob(), 200))?;

    // Assert
    result.assert_no_element_emitted(100).await;

    // Act
    tx.unbounded_send(Sequenced::with_timestamp(TestData::person_charlie(), 300))?; // last in window
    let window = result.unwrap_next(500).await.unwrap();

    // Assert
    assert_eq!(window.timestamp(), 300);
    assert_eq!(
        window.into_inner(),
        vec![
            TestData::person_alice(),
            TestData::person_bob(),
            TestData::person_charlie()
        ]
    );

    Ok(())
}

#[tokio::test]
#[should_panic(expected = "window size must be at least 1")]
async fn test_window_zero_panics() {
    // Arrange
    let (_, stream) = test_channel::<Sequenced<TestData>>();

    // Act & Assert
    let _ = stream.window_by_count::<Sequenced<Vec<TestData>>>(0);
}

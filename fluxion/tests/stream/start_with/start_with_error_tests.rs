// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::stream::start_with::start_with_ext::StartWithExt;
use fluxion_test_utils::{
    helpers::{test_channel_with_errors, unwrap_stream},
    sequenced::Sequenced,
};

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
    let item1 = unwrap_stream(&mut result, 100).await;

    // Assert
    assert!(matches!(item1, StreamItem::Value(_)));

    // Act
    let item2 = unwrap_stream(&mut result, 100).await;

    // Assert
    assert!(matches!(item2, StreamItem::Error(_)));

    // Act
    let item3 = unwrap_stream(&mut result, 100).await;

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
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(_)
    ));
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(_)
    ));
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(_)
    ));

    Ok(())
}

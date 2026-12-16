// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::stream::start_with::start_with_ext::StartWithExt;
use fluxion_test_utils::{
    helpers::{test_channel_with_errors, unwrap_stream},
    sequenced::Sequenced,
    test_data::{person_alice, person_bob, TestData},
};

#[tokio::test]
async fn test_map_ordered_then_start_with_propagates_error() -> Result<()> {
    // Arrange & Act
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut result = stream
        .map_ordered(|x| x)
        .start_with(vec![StreamItem::Value(Sequenced::new(person_bob()))]);

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(val) if val.clone().into_inner() == person_bob()
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_alice())))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Value(val) if val.clone().into_inner() == person_alice()
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Map error")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    Ok(())
}

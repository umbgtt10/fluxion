// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::runtime::impls::tokio::TokioTimer;
use fluxion_rx::runtime::timer::Timer;
use fluxion_rx::stream::take_latest_when::take_latest_when_ext::TakeLatestWhenExt;
use fluxion_rx::time::debounce::debounce_ext::DebounceExt;
use fluxion_rx::time::tokio_timestamped::TokioTimestamped;
use fluxion_test_utils::{
    helpers::{assert_no_element_emitted, test_channel_with_errors, unwrap_stream},
    test_data::{person_alice, person_bob, TestData},
};
use std::time::Duration;
use tokio::time::{advance, pause};

#[tokio::test]
async fn test_take_latest_when_debounce_error_propagation() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx_source, source) = test_channel_with_errors::<TokioTimestamped<TestData>>();
    let (tx_trigger, trigger) = test_channel_with_errors::<TokioTimestamped<TestData>>();
    let mut processed = source
        .take_latest_when(trigger, |_| true)
        .debounce(Duration::from_millis(500));

    // Act
    tx_source.unbounded_send(StreamItem::Value(TokioTimestamped::new(
        person_alice(),
        timer.now(),
    )))?;
    let error = FluxionError::stream_error("trigger error");
    tx_trigger.unbounded_send(StreamItem::Error(error.clone()))?;

    // Assert
    assert_eq!(
        unwrap_stream(&mut processed, 100)
            .await
            .err()
            .unwrap()
            .to_string(),
        error.to_string()
    );

    // Act
    tx_trigger.unbounded_send(StreamItem::Value(TokioTimestamped::new(
        person_bob(),
        timer.now(),
    )))?;

    // Assert
    assert_no_element_emitted(&mut processed, 0).await;

    // Act
    advance(Duration::from_millis(500)).await;

    // Assert
    assert_eq!(
        unwrap_stream(&mut processed, 100).await.unwrap().value,
        person_alice()
    );

    Ok(())
}

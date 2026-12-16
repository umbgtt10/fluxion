// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::time::sample::sample_ext::SampleExt;
use fluxion_rx::time::tokio_timestamped::TokioTimestamped;
use fluxion_test_utils::helpers::{recv_timeout, test_channel_with_errors};
use fluxion_test_utils::test_data::TestData;
use futures::channel::mpsc::unbounded;
use futures::StreamExt;
use std::time::Duration;
use tokio::spawn;
use tokio::time::pause;

#[tokio::test]
async fn test_sample_chained_error_propagation() -> Result<()> {
    // Arrange
    pause();

    let (tx, stream) = test_channel_with_errors::<TokioTimestamped<TestData>>();
    let sample_duration = Duration::from_millis(100);

    let pipeline = stream
        .map_ordered(|item| TokioTimestamped::new(item.value, item.timestamp))
        .sample(sample_duration);

    let (result_tx, mut result_rx) = unbounded();

    spawn(async move {
        let mut stream = pipeline;
        while let Some(item) = stream.next().await {
            result_tx.unbounded_send(item).unwrap();
        }
    });

    // Act
    let error = FluxionError::stream_error("Chain Error");
    tx.unbounded_send(StreamItem::Error(error))?;

    // Assert
    assert!(matches!(
        recv_timeout(&mut result_rx, 100).await.unwrap(),
        StreamItem::Error(e) if e.to_string() == "Stream processing error: Chain Error"
    ));

    Ok(())
}

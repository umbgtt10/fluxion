// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_rx::runtime::impls::tokio::TokioTimer;
use fluxion_rx::runtime::timer::Timer;
use fluxion_rx::time::sample::sample_ext::SampleExt;
use fluxion_rx::time::tokio_timestamped::TokioTimestamped;
use fluxion_test_utils::{
    helpers::{assert_no_recv, recv_timeout, test_channel},
    test_data::{person_alice, person_bob, person_charlie, TestData},
};
use futures::channel::mpsc::unbounded;
use futures::StreamExt;
use std::time::Duration;
use tokio::spawn;
use tokio::time::{advance, pause};

#[tokio::test]
async fn test_sample_emits_latest_in_window() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let sampled = stream.sample(Duration::from_millis(100));
    let (result_tx, mut result_rx) = unbounded();

    spawn(async move {
        let mut stream = sampled;
        while let Some(item) = stream.next().await {
            result_tx.unbounded_send(item.unwrap().value).unwrap();
        }
    });

    // Act
    tx.unbounded_send(TokioTimestamped::new(person_alice(), timer.now()))?;
    advance(Duration::from_millis(50)).await;
    tx.unbounded_send(TokioTimestamped::new(person_bob(), timer.now()))?;

    // Assert
    assert_no_recv(&mut result_rx, 10).await;

    // Act
    advance(Duration::from_millis(50)).await;

    // Assert
    assert_eq!(
        recv_timeout(&mut result_rx, 1000).await.unwrap(),
        person_bob()
    );

    Ok(())
}

#[tokio::test]
async fn test_sample_multiple_periods_without_values() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let sampled = stream.sample(Duration::from_millis(100));
    let (result_tx, mut result_rx) = unbounded();

    spawn(async move {
        let mut stream = sampled;
        while let Some(item) = stream.next().await {
            let _ = result_tx.unbounded_send(item.unwrap().value);
        }
    });

    // Act
    advance(Duration::from_millis(100)).await;

    // Assert
    assert_no_recv(&mut result_rx, 10).await;

    // Act
    advance(Duration::from_millis(100)).await;

    // Assert
    assert_no_recv(&mut result_rx, 10).await;

    // Act
    advance(Duration::from_millis(100)).await;

    // Assert
    assert_no_recv(&mut result_rx, 10).await;

    // Act
    advance(Duration::from_millis(50)).await;
    tx.unbounded_send(TokioTimestamped::new(person_alice(), timer.now()))?;
    advance(Duration::from_millis(50)).await;

    // Assert
    assert_eq!(
        recv_timeout(&mut result_rx, 1000).await.unwrap(),
        person_alice()
    );

    Ok(())
}

#[tokio::test]
async fn test_sample_no_emission_if_no_value() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let sampled = stream.sample(Duration::from_millis(100));

    let (result_tx, mut result_rx) = unbounded();

    spawn(async move {
        let mut stream = sampled;
        while let Some(item) = stream.next().await {
            let _ = result_tx.unbounded_send(item.unwrap().value);
        }
    });

    // Act
    advance(Duration::from_millis(100)).await;

    // Assert
    assert_no_recv(&mut result_rx, 100).await;

    // Act
    advance(Duration::from_millis(50)).await;
    tx.unbounded_send(TokioTimestamped::new(person_charlie(), timer.now()))?;
    advance(Duration::from_millis(50)).await;

    // Assert
    assert_eq!(
        recv_timeout(&mut result_rx, 1000).await.unwrap(),
        person_charlie()
    );

    Ok(())
}

#[tokio::test]
async fn test_sample_stream_ends_with_pending_value() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let sampled = stream.sample(Duration::from_millis(100));
    let (result_tx, mut result_rx) = unbounded();

    spawn(async move {
        let mut stream = sampled;
        while let Some(item) = stream.next().await {
            let _ = result_tx.unbounded_send(item.unwrap().value);
        }
    });

    // Act - send value mid-period then close stream
    advance(Duration::from_millis(50)).await;
    tx.unbounded_send(TokioTimestamped::new(person_bob(), timer.now()))?;

    // Drop sender before sample period completes - stream ends with pending value
    drop(tx);

    // Assert - stream ends, pending value is NOT emitted (sample only emits on timer)
    advance(Duration::from_millis(100)).await;
    assert_no_recv(&mut result_rx, 100).await;

    Ok(())
}

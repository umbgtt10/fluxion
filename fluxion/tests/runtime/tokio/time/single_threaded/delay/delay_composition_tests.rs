// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_core::into_stream::IntoStream;
use fluxion_rx::runtime::impls::tokio::TokioTimer;
use fluxion_rx::runtime::timer::Timer;
use fluxion_rx::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::stream::merge_with::merged_stream::MergedStream;
use fluxion_rx::time::delay::delay_ext::DelayExt;
use fluxion_rx::time::tokio_timestamped::TokioTimestamped;
use fluxion_test_utils::{
    helpers::{assert_no_element_emitted, test_channel, unwrap_stream},
    test_data::{person_alice, person_bob, person_charlie, TestData},
};
use std::time::Duration;
use tokio::time::{advance, pause};

#[tokio::test]
async fn test_delay_before_map_ordered() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut processed =
        stream
            .delay(Duration::from_secs(1))
            .map_ordered(|item: TokioTimestamped<_>| {
                // Transform Alice to Bob
                let transformed = if item.value == person_alice() {
                    person_bob()
                } else {
                    item.value.clone()
                };
                TokioTimestamped::new(transformed, item.timestamp)
            });

    // Act
    tx.unbounded_send(TokioTimestamped::new(person_alice(), timer.now()))?;
    advance(Duration::from_millis(100)).await;

    // Assert
    assert_no_element_emitted(&mut processed, 100).await;

    // Act
    advance(Duration::from_millis(900)).await;

    // Assert
    assert_eq!(
        unwrap_stream(&mut processed, 100).await.unwrap().value,
        person_bob()
    );

    Ok(())
}

#[tokio::test]
async fn test_delay_chaining_with_filter_ordered() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut processed = stream
        .filter_ordered(|data: &_| *data == person_alice() || *data == person_charlie())
        .delay(Duration::from_secs(1));

    // Act
    tx.unbounded_send(TokioTimestamped::new(person_alice(), timer.now()))?;
    advance(Duration::from_millis(100)).await;
    assert_no_element_emitted(&mut processed, 100).await;
    advance(Duration::from_millis(900)).await;

    // Assert
    assert_eq!(
        unwrap_stream(&mut processed, 100).await.unwrap().value,
        person_alice()
    );

    // Act
    tx.unbounded_send(TokioTimestamped::new(person_bob(), timer.now()))?;
    tx.unbounded_send(TokioTimestamped::new(person_charlie(), timer.now()))?;
    advance(Duration::from_millis(100)).await;

    // Assert
    assert_no_element_emitted(&mut processed, 100).await;

    // Act
    advance(Duration::from_millis(1000)).await;

    // Assert
    assert_eq!(
        unwrap_stream(&mut processed, 100).await.unwrap().value,
        person_charlie()
    );

    Ok(())
}

#[tokio::test]
async fn test_delay_chaining_with_map_ordered() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut processed = stream
        .map_ordered(|item: TokioTimestamped<_>| {
            // Transform Alice to Bob
            let transformed = if item.value == person_alice() {
                person_bob()
            } else {
                item.value.clone()
            };
            TokioTimestamped::new(transformed, item.timestamp)
        })
        .delay(Duration::from_secs(1));

    // Act
    tx.unbounded_send(TokioTimestamped::new(person_alice(), timer.now()))?;
    advance(Duration::from_millis(100)).await;
    assert_no_element_emitted(&mut processed, 100).await;
    advance(Duration::from_millis(900)).await;

    // Assert
    assert_eq!(
        unwrap_stream(&mut processed, 100).await.unwrap().value,
        person_bob()
    );

    // Act
    tx.unbounded_send(TokioTimestamped::new(person_charlie(), timer.now()))?;
    advance(Duration::from_millis(100)).await;

    // Assert
    assert_no_element_emitted(&mut processed, 100).await;

    // Act
    advance(Duration::from_millis(900)).await;

    // Assert
    assert_eq!(
        unwrap_stream(&mut processed, 100).await.unwrap().value,
        person_charlie()
    );

    Ok(())
}

#[tokio::test]
async fn test_merge_with_then_delay() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx1, stream1) = test_channel::<TokioTimestamped<TestData>>();
    let (tx2, stream2) = test_channel::<TokioTimestamped<TestData>>();
    let mut processed = MergedStream::seed::<TokioTimestamped<TestData>>(0)
        .merge_with(stream1, |value, state| {
            *state += 1;
            value // Pass through
        })
        .merge_with(stream2, |value, state| {
            *state += 1;
            value // Pass through
        })
        .into_stream()
        .delay(Duration::from_millis(200));

    // Act
    tx1.unbounded_send(TokioTimestamped::new(person_alice(), timer.now()))?;
    assert_no_element_emitted(&mut processed, 0).await;
    advance(Duration::from_millis(100)).await;

    // Assert
    assert_no_element_emitted(&mut processed, 0).await;

    // Act
    tx2.unbounded_send(TokioTimestamped::new(person_bob(), timer.now()))?;
    advance(Duration::from_millis(100)).await;

    // Assert
    assert_eq!(
        unwrap_stream(&mut processed, 100).await.unwrap().value,
        person_alice()
    );
    assert_no_element_emitted(&mut processed, 0).await;

    // Act
    advance(Duration::from_millis(100)).await;

    // Assert
    assert_eq!(
        unwrap_stream(&mut processed, 100).await.unwrap().value,
        person_bob()
    );

    Ok(())
}

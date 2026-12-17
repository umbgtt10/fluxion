// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use fluxion_core::stream_item::StreamItem;
use fluxion_rx::runtime::impls::tokio::tokio_runtime::TokioRuntime;
use fluxion_rx::runtime::impls::tokio::tokio_timer::TokioTimer;
use fluxion_rx::runtime::timer::Timer;
use fluxion_rx::time::sample::sample_stream::SampleStream;
use fluxion_rx::time::tokio_timestamped::TokioTimestamped;
use fluxion_test_utils::helpers::test_channel;
use fluxion_test_utils::test_data::TestData;
use fluxion_test_utils::test_stream_ext::TestStreamExt;
use futures::StreamExt;
use futures::stream::unfold;
use std::time::Duration;
use tokio::time::{advance, pause};

#[tokio::test]
async fn poll_next_after_the_end_returns_none_again() {
    // Arrange
    pause();
    let once = unfold(false, |done| async move {
        (!done).then(|| {
            let reading = TokioTimestamped::new(TestData::person_alice(), TokioTimer.now());
            (StreamItem::Value(reading), true)
        })
    });
    let mut sampled = Box::pin(SampleStream::<_, _, TokioRuntime>::new(
        once,
        Duration::from_millis(100),
    ));
    let end = sampled.next().await;

    // Act
    let after_end = sampled.next().await;

    // Assert
    assert!(end.is_none());
    assert!(after_end.is_none());
}

#[tokio::test]
async fn poll_next_at_the_tick_emits_the_latest_value() {
    // Arrange
    let timer = TokioTimer;
    pause();
    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut sampled = Box::pin(SampleStream::<_, _, TokioRuntime>::new(
        stream,
        Duration::from_millis(100),
    ));
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))
        .unwrap();
    tx.unbounded_send(TokioTimestamped::new(TestData::person_bob(), timer.now()))
        .unwrap();

    // Act & Assert
    sampled.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(100)).await;

    // Assert
    assert_eq!(
        *sampled.unwrap_next(100).await.unwrap().value(),
        TestData::person_bob()
    );
}

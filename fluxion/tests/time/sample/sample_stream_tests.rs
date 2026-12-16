// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use fluxion_rx::runtime::impls::tokio::tokio_runtime::TokioRuntime;
use fluxion_rx::runtime::impls::tokio::tokio_timer::TokioTimer;
use fluxion_rx::runtime::timer::Timer;
use fluxion_rx::time::sample::sample_stream::SampleStream;
use fluxion_rx::time::tokio_timestamped::TokioTimestamped;
use fluxion_test_utils::helpers::{assert_no_element_emitted, test_channel, unwrap_stream};
use fluxion_test_utils::test_data::{person_alice, person_bob, TestData};
use std::time::Duration;
use tokio::time::{advance, pause};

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
    tx.unbounded_send(TokioTimestamped::new(person_alice(), timer.now()))
        .unwrap();
    tx.unbounded_send(TokioTimestamped::new(person_bob(), timer.now()))
        .unwrap();

    // Act & Assert
    assert_no_element_emitted(&mut sampled, 0).await;

    // Act
    advance(Duration::from_millis(100)).await;

    // Assert
    assert_eq!(
        *unwrap_stream(&mut sampled, 100).await.unwrap().value(),
        person_bob()
    );
}

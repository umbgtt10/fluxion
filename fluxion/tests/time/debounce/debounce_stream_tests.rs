// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use fluxion_rx::runtime::impls::tokio::tokio_runtime::TokioRuntime;
use fluxion_rx::runtime::impls::tokio::tokio_timer::TokioTimer;
use fluxion_rx::runtime::timer::Timer;
use fluxion_rx::time::debounce::debounce_stream::DebounceStream;
use fluxion_rx::time::tokio_timestamped::TokioTimestamped;
use fluxion_test_utils::helpers::test_channel;
use fluxion_test_utils::test_data::TestData;
use fluxion_test_utils::test_stream_ext::TestStreamExt;
use std::time::Duration;
use tokio::time::{advance, pause};

#[tokio::test]
async fn poll_next_after_the_quiet_period_emits_the_value() {
    // Arrange
    let timer = TokioTimer;
    pause();
    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut debounced = Box::pin(DebounceStream::<_, _, TokioRuntime>::new(
        stream,
        Duration::from_millis(500),
    ));
    tx.unbounded_send(TokioTimestamped::new(TestData::person_alice(), timer.now()))
        .unwrap();

    // Act & Assert
    debounced.assert_no_element_emitted(0).await;

    // Act
    advance(Duration::from_millis(500)).await;

    // Assert
    assert_eq!(
        *debounced.unwrap_next(100).await.unwrap().value(),
        TestData::person_alice()
    );
}

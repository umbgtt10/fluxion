// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use fluxion_core::stream_item::StreamItem;
use fluxion_rx::runtime::impls::tokio::tokio_runtime::TokioRuntime;
use fluxion_rx::runtime::impls::tokio::tokio_timer::TokioTimer;
use fluxion_rx::runtime::timer::Timer;
use fluxion_rx::time::delay::delay_future::DelayFuture;
use fluxion_rx::time::tokio_timestamped::TokioTimestamped;
use fluxion_test_utils::test_data::TestData;
use std::time::Duration;
use tokio::time::pause;

#[tokio::test]
async fn poll_after_the_delay_yields_the_value() {
    // Arrange
    let timer = TokioTimer;
    pause();
    let value = TokioTimestamped::new(TestData::person_alice(), timer.now());
    let future = DelayFuture::<_, TokioRuntime>::new(
        timer.sleep_future(Duration::from_millis(200)),
        value.clone(),
    );

    // Act
    let item = future.await;

    // Assert
    assert_eq!(item, StreamItem::Value(value));
}

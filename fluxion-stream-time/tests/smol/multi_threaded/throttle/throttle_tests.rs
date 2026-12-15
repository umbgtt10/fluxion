// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::smol::helpers::{person_alice, test_channel};
use fluxion_runtime::impls::smol::SmolTimer;
use fluxion_runtime::timer::Timer;
use fluxion_stream_time::{SmolTimestamped, ThrottleExt};
use futures::StreamExt;
use std::time::Duration;

#[test]
fn test_throttle_smol_multi_threaded() {
    // Arrange
    let executor = smol::Executor::new();
    futures::executor::block_on(executor.run(async {
        let (tx, rx) = test_channel();
        let mut throttled = rx.throttle(Duration::from_millis(50));
        let timer = SmolTimer;

        executor
            .spawn(async move {
                // Act
                tx.try_send(SmolTimestamped::new(person_alice(), timer.now()))
                    .unwrap();
                // Wait for throttled result
                smol::Timer::after(Duration::from_millis(60)).await;
                tx.try_send(SmolTimestamped::new(person_alice(), timer.now()))
                    .unwrap();
            })
            .detach();

        // Assert
        assert!(throttled.next().await.is_some());
    }));
}

// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::smol::time::helpers::{person_alice, test_channel};
use fluxion_rx::runtime::impls::smol::SmolTimer;
use fluxion_rx::runtime::timer::Timer;
use fluxion_rx::time::delay::delay_ext::DelayExt;
use fluxion_rx::time::smol_timestamped::SmolTimestamped;
use futures::executor::block_on;
use futures::StreamExt;
use smol::Executor;
use std::time::Duration;
use std::time::Instant;

#[test]
fn test_delay_smol_multi_threaded() {
    // Arrange
    let executor = Executor::new();
    block_on(executor.run(async {
        let (tx, rx) = test_channel();
        let mut delayed = rx.delay(Duration::from_millis(50));
        let timer = SmolTimer;

        executor
            .spawn(async move {
                // Act
                tx.try_send(SmolTimestamped::new(person_alice(), timer.now()))
                    .unwrap();
            })
            .detach();

        let start = Instant::now();
        let result = delayed.next().await;
        let elapsed = start.elapsed();

        // Assert
        assert!(result.is_some());
        assert!(elapsed >= Duration::from_millis(40)); // Allow 10ms tolerance
    }));
}

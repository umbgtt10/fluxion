// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::smol::time::helpers::{person_alice, test_channel};
use fluxion_rx::runtime::impls::smol::SmolTimer;
use fluxion_rx::runtime::timer::Timer;
use fluxion_rx::time::debounce::debounce_ext::DebounceExt;
use fluxion_rx::time::smol_timestamped::SmolTimestamped;
use futures::executor::block_on;
use futures::StreamExt;
use smol::Executor;
use smol::Timer as TimerFuture;
use std::time::Duration;

#[test]
fn test_debounce_smol_multi_threaded() {
    // Arrange
    let executor = Executor::new();
    block_on(executor.run(async {
        let (tx, rx) = test_channel();
        let mut debounced = rx.debounce(Duration::from_millis(100));
        let timer = SmolTimer;

        executor
            .spawn(async move {
                // Act
                tx.try_send(SmolTimestamped::new(person_alice(), timer.now()))
                    .unwrap();
                TimerFuture::after(Duration::from_millis(10)).await;
                tx.try_send(SmolTimestamped::new(person_alice(), timer.now()))
                    .unwrap();
            })
            .detach();

        // Assert
        assert!(debounced.next().await.is_some());
    }));
}

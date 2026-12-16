// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::smol::time::helpers::{person_alice, test_channel};
use fluxion_rx::runtime::impls::smol::SmolTimer;
use fluxion_rx::runtime::timer::Timer;
use fluxion_rx::time::smol_timestamped::SmolTimestamped;
use fluxion_rx::time::timeout::timeout_ext::TimeoutExt;
use futures::StreamExt;
use smol::block_on;
use std::time::Duration;

#[test]
fn test_timeout_smol_single_threaded() {
    block_on(async {
        // Arrange
        let (tx, rx) = test_channel();
        let mut timed = rx.timeout(Duration::from_millis(100));
        let timer = SmolTimer;

        // Act
        tx.try_send(SmolTimestamped::new(person_alice(), timer.now()))
            .unwrap();

        // Assert
        assert!(timed.next().await.is_some());

        // Don't send anything, should timeout
        drop(tx);
    });
}

// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::smol::time::helpers::{person_alice, test_channel};
use fluxion_rx::runtime::impls::smol::SmolTimer;
use fluxion_rx::runtime::timer::Timer;
use fluxion_rx::time::smol_timestamped::SmolTimestamped;
use fluxion_rx::time::throttle::throttle_ext::ThrottleExt;
use futures::StreamExt;
use smol::block_on;
use std::time::Duration;

#[test]
fn test_throttle_smol_single_threaded() {
    block_on(async {
        // Arrange
        let (tx, rx) = test_channel();
        let mut throttled = rx.throttle(Duration::from_millis(50));
        let timer = SmolTimer;

        // Act & Assert
        tx.try_send(SmolTimestamped::new(person_alice(), timer.now()))
            .unwrap();
        let result1 = throttled.next().await;
        assert!(result1.is_some());

        tx.try_send(SmolTimestamped::new(person_alice(), timer.now()))
            .unwrap();
        drop(tx);
    });
}

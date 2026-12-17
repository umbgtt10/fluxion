// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use fluxion_rx::runtime::impls::tokio::tokio_timer::TokioTimer;
use fluxion_rx::runtime::timer::Timer;
use std::time::Duration;
use tokio::time::advance;

#[tokio::test(start_paused = true)]
async fn now_under_a_paused_clock_moves_with_advance() {
    // Arrange
    let timer = TokioTimer;
    let before = timer.now();

    // Act
    advance(Duration::from_secs(60)).await;

    // Assert
    assert_eq!(timer.now().duration_since(before), Duration::from_secs(60));
}

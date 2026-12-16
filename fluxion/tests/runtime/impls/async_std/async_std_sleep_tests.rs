// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use fluxion_rx::runtime::impls::async_std::async_std_sleep::AsyncStdSleep;
use futures::FutureExt;
use std::time::Duration;

#[test]
fn new_one_hour_pending_at_first_poll() {
    // Arrange & Act
    let polled = AsyncStdSleep::new(Duration::from_secs(3600)).now_or_never();

    // Assert
    assert_eq!(polled, None);
}

#[test]
fn new_zero_duration_ready_at_first_poll() {
    // Arrange & Act
    let polled = AsyncStdSleep::new(Duration::ZERO).now_or_never();

    // Assert
    assert_eq!(polled, Some(()));
}

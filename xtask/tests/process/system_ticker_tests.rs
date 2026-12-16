// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use std::time::Duration;
use xtask::process::system_ticker::SystemTicker;
use xtask::process::ticker::Ticker;

#[test]
fn period_returns_the_period_it_was_given() {
    // Arrange
    let ticker = SystemTicker::new(Duration::from_millis(100));

    // Act
    let period = ticker.period();

    // Assert
    assert_eq!(period, Duration::from_millis(100));
}

// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use std::time::Duration;
use xtask::process::ticker::Ticker;

// Ticks without waiting, so a time limit runs out at once.
pub struct NoWaitTicker {
    period: Duration,
}

impl NoWaitTicker {
    pub fn new(period: Duration) -> Self {
        Self { period }
    }
}

impl Ticker for NoWaitTicker {
    fn period(&self) -> Duration {
        self.period
    }

    fn tick(&self) {}
}

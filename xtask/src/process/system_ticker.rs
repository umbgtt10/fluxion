// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::process::ticker::Ticker;
use std::thread::sleep;
use std::time::Duration;

pub struct SystemTicker {
    period: Duration,
}

impl SystemTicker {
    pub fn new(period: Duration) -> Self {
        Self { period }
    }
}

impl Ticker for SystemTicker {
    fn period(&self) -> Duration {
        self.period
    }

    fn tick(&self) {
        sleep(self.period);
    }
}

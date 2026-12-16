// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use core::{ops, time::Duration};
use js_sys::Date;

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WasmInstant(u64);

impl WasmInstant {
    pub fn now() -> Self {
        WasmInstant(Date::now() as u64)
    }
}

impl ops::Sub for WasmInstant {
    type Output = Duration;

    fn sub(self, other: WasmInstant) -> Duration {
        Duration::from_millis(self.0.saturating_sub(other.0))
    }
}

impl ops::Add<Duration> for WasmInstant {
    type Output = WasmInstant;

    fn add(self, duration: Duration) -> WasmInstant {
        WasmInstant(self.0 + duration.as_millis() as u64)
    }
}

impl ops::Sub<Duration> for WasmInstant {
    type Output = WasmInstant;

    fn sub(self, duration: Duration) -> WasmInstant {
        WasmInstant(self.0.saturating_sub(duration.as_millis() as u64))
    }
}

impl ops::AddAssign<Duration> for WasmInstant {
    fn add_assign(&mut self, duration: Duration) {
        self.0 += duration.as_millis() as u64;
    }
}

impl ops::SubAssign<Duration> for WasmInstant {
    fn sub_assign(&mut self, duration: Duration) {
        self.0 = self.0.saturating_sub(duration.as_millis() as u64);
    }
}

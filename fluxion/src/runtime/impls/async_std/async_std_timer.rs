// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::impls::async_std::async_std_sleep::AsyncStdSleep;
use crate::runtime::timer::Timer;
use std::time::{Duration, Instant};

#[derive(Clone, Debug, Default)]
pub struct AsyncStdTimer;

impl Timer for AsyncStdTimer {
    type Sleep = AsyncStdSleep;

    type Instant = Instant;

    fn sleep_future(&self, duration: Duration) -> Self::Sleep {
        AsyncStdSleep::new(duration)
    }

    fn now(&self) -> Self::Instant {
        Instant::now()
    }
}

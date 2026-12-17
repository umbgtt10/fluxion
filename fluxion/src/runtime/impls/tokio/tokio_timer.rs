// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::timer::Timer;
use std::time::{Duration, Instant};
use tokio::time::{Instant as TokioInstant, Sleep, sleep};

/// The tokio timer. It reads tokio's clock, as its sleeps do: under a paused
/// clock, `now` moves only when the clock is advanced.
#[derive(Clone, Debug, Default)]
pub struct TokioTimer;

impl Timer for TokioTimer {
    type Sleep = Sleep;

    type Instant = Instant;

    fn sleep_future(&self, duration: Duration) -> Self::Sleep {
        sleep(duration)
    }

    fn now(&self) -> Self::Instant {
        TokioInstant::now().into_std()
    }
}

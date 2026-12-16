// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::impls::embassy::embassy_instant::EmbassyInstant;
use crate::runtime::timer::Timer;
use core::time::Duration;
use embassy_time::Instant;
use embassy_time::Timer as TimerFuture;

#[derive(Clone, Debug, Default)]
pub struct EmbassyTimer;

impl Timer for EmbassyTimer {
    type Sleep = TimerFuture;
    type Instant = EmbassyInstant;

    fn sleep_future(&self, duration: Duration) -> Self::Sleep {
        TimerFuture::at((self.now() + duration).into_embassy())
    }

    fn now(&self) -> Self::Instant {
        EmbassyInstant::from_embassy(Instant::now())
    }
}

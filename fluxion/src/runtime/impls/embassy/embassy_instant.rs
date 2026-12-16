// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use core::ops::{Add, AddAssign, Sub, SubAssign};
use core::time::Duration;
use embassy_time::Duration as EmbassyDuration;
use embassy_time::Instant;

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct EmbassyInstant(Instant);

impl EmbassyInstant {
    pub fn from_embassy(instant: Instant) -> Self {
        Self(instant)
    }

    pub fn into_embassy(self) -> Instant {
        self.0
    }

    fn core_duration(duration: EmbassyDuration) -> Duration {
        Duration::from_micros(duration.as_micros())
    }

    fn embassy_duration(duration: Duration) -> EmbassyDuration {
        EmbassyDuration::from_micros(duration.as_micros() as u64)
    }
}

impl Add<Duration> for EmbassyInstant {
    type Output = EmbassyInstant;

    fn add(self, duration: Duration) -> Self::Output {
        EmbassyInstant(self.0 + Self::embassy_duration(duration))
    }
}

impl Sub<Duration> for EmbassyInstant {
    type Output = EmbassyInstant;

    fn sub(self, duration: Duration) -> Self::Output {
        EmbassyInstant(self.0 - Self::embassy_duration(duration))
    }
}

impl Sub<EmbassyInstant> for EmbassyInstant {
    type Output = Duration;

    fn sub(self, other: EmbassyInstant) -> Self::Output {
        Self::core_duration(self.0 - other.0)
    }
}

impl AddAssign<Duration> for EmbassyInstant {
    fn add_assign(&mut self, duration: Duration) {
        self.0 += Self::embassy_duration(duration);
    }
}

impl SubAssign<Duration> for EmbassyInstant {
    fn sub_assign(&mut self, duration: Duration) {
        self.0 -= Self::embassy_duration(duration);
    }
}

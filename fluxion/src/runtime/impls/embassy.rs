// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

#[cfg(feature = "runtime-embassy")]
use crate::runtime::{runtime::Runtime, timer::Timer};

#[cfg(feature = "runtime-embassy")]
extern crate alloc;

#[cfg(feature = "runtime-embassy")]
use core::prelude::rust_2024::derive;

#[cfg(feature = "runtime-embassy")]
use core::marker::{Copy, Sized};

#[cfg(feature = "runtime-embassy")]
use core::clone::Clone;

#[cfg(feature = "runtime-embassy")]
use core::fmt::Debug;

#[cfg(feature = "runtime-embassy")]
use core::default::Default;

#[cfg(feature = "runtime-embassy")]
use core::cmp::{Eq, Ord, PartialEq, PartialOrd};

#[cfg(feature = "runtime-embassy")]
use crate::runtime::mutex::MutexLike;

#[cfg(feature = "runtime-embassy")]
use spin::{Mutex, MutexGuard};

#[cfg(feature = "runtime-embassy")]
use alloc::sync::Arc;

#[cfg(feature = "runtime-embassy")]
use core::ops::{Add, AddAssign, Sub, SubAssign};

#[cfg(feature = "runtime-embassy")]
use core::time::Duration;

#[cfg(feature = "runtime-embassy")]
use embassy_time::Duration as EmbassyDuration;

#[cfg(feature = "runtime-embassy")]
use embassy_time::Instant;

#[cfg(feature = "runtime-embassy")]
use embassy_time::Timer as TimerFuture;

#[cfg(feature = "runtime-embassy")]
impl<T: ?Sized> MutexLike<T> for Arc<Mutex<T>> {
    type Guard<'a>
        = MutexGuard<'a, T>
    where
        Self: 'a,
        T: 'a;

    fn new(value: T) -> Self
    where
        T: Sized,
    {
        Arc::new(Mutex::new(value))
    }

    fn lock(&self) -> Self::Guard<'_> {
        (**self).lock()
    }
}

#[cfg(feature = "runtime-embassy")]
#[derive(Debug)]
pub struct EmbassyRuntime;

#[cfg(feature = "runtime-embassy")]
impl Runtime for EmbassyRuntime {
    type Mutex<T: ?Sized> = Arc<Mutex<T>>;
    type Timer = EmbassyTimer;
    type Instant = EmbassyInstant;
}

#[cfg(feature = "runtime-embassy")]
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct EmbassyInstant(Instant);

#[cfg(feature = "runtime-embassy")]
impl EmbassyInstant {
    pub fn from_embassy(instant: Instant) -> Self {
        Self(instant)
    }

    pub fn into_embassy(self) -> Instant {
        self.0
    }
}

#[cfg(feature = "runtime-embassy")]
fn to_embassy_duration(duration: Duration) -> EmbassyDuration {
    EmbassyDuration::from_micros(duration.as_micros() as u64)
}

#[cfg(feature = "runtime-embassy")]
fn to_core_duration(duration: EmbassyDuration) -> Duration {
    Duration::from_micros(duration.as_micros())
}

#[cfg(feature = "runtime-embassy")]
impl Add<Duration> for EmbassyInstant {
    type Output = EmbassyInstant;

    fn add(self, duration: Duration) -> Self::Output {
        EmbassyInstant(self.0 + to_embassy_duration(duration))
    }
}

#[cfg(feature = "runtime-embassy")]
impl Sub<Duration> for EmbassyInstant {
    type Output = EmbassyInstant;

    fn sub(self, duration: Duration) -> Self::Output {
        EmbassyInstant(self.0 - to_embassy_duration(duration))
    }
}

#[cfg(feature = "runtime-embassy")]
impl Sub<EmbassyInstant> for EmbassyInstant {
    type Output = Duration;

    fn sub(self, other: EmbassyInstant) -> Self::Output {
        to_core_duration(self.0 - other.0)
    }
}

#[cfg(feature = "runtime-embassy")]
impl AddAssign<Duration> for EmbassyInstant {
    fn add_assign(&mut self, duration: Duration) {
        self.0 += to_embassy_duration(duration);
    }
}

#[cfg(feature = "runtime-embassy")]
impl SubAssign<Duration> for EmbassyInstant {
    fn sub_assign(&mut self, duration: Duration) {
        self.0 -= to_embassy_duration(duration);
    }
}

#[cfg(feature = "runtime-embassy")]
#[derive(Clone, Debug, Default)]
pub struct EmbassyTimer;

#[cfg(feature = "runtime-embassy")]
impl Timer for EmbassyTimer {
    type Sleep = TimerFuture;
    type Instant = EmbassyInstant;

    fn sleep_future(&self, duration: Duration) -> Self::Sleep {
        TimerFuture::after(to_embassy_duration(duration))
    }

    fn now(&self) -> Self::Instant {
        EmbassyInstant(Instant::now())
    }
}

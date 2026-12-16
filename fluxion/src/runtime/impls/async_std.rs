// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

#[cfg(feature = "runtime-async-std")]
use std::sync::Arc;

#[cfg(feature = "runtime-async-std")]
use parking_lot::Mutex;

#[cfg(feature = "runtime-async-std")]
use crate::runtime::{runtime::Runtime, timer::Timer};

#[cfg(feature = "runtime-async-std")]
use async_io::Timer as AsyncIoTimer;

#[cfg(feature = "runtime-async-std")]
use core::future::Future;

#[cfg(feature = "runtime-async-std")]
use core::pin::Pin;

#[cfg(feature = "runtime-async-std")]
use core::task::{Context, Poll};

#[cfg(feature = "runtime-async-std")]
use std::time::{Duration, Instant};

#[cfg(feature = "runtime-async-std")]
#[derive(Debug)]
pub struct AsyncStdRuntime;

#[cfg(feature = "runtime-async-std")]
impl Runtime for AsyncStdRuntime {
    type Mutex<T: ?Sized> = Arc<Mutex<T>>;
    type Timer = AsyncStdTimer;
    type Instant = Instant;
}

#[cfg(feature = "runtime-async-std")]
#[derive(Clone, Debug, Default)]
pub struct AsyncStdTimer;

#[cfg(feature = "runtime-async-std")]
pub struct AsyncStdSleep {
    timer: AsyncIoTimer,
}

#[cfg(feature = "runtime-async-std")]
impl AsyncStdSleep {
    fn new(duration: Duration) -> Self {
        Self {
            timer: AsyncIoTimer::after(duration),
        }
    }
}

#[cfg(feature = "runtime-async-std")]
impl Future for AsyncStdSleep {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        Pin::new(&mut self.timer).poll(cx).map(|_| ())
    }
}

#[cfg(feature = "runtime-async-std")]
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

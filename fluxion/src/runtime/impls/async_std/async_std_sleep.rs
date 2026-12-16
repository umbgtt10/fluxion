// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use async_io::Timer as AsyncIoTimer;
use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll};
use std::time::Duration;

pub struct AsyncStdSleep {
    timer: AsyncIoTimer,
}

impl AsyncStdSleep {
    pub fn new(duration: Duration) -> Self {
        Self {
            timer: AsyncIoTimer::after(duration),
        }
    }
}

impl Future for AsyncStdSleep {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        Pin::new(&mut self.timer).poll(cx).map(|_| ())
    }
}

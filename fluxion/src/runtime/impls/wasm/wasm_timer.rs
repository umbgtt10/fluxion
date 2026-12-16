// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::impls::wasm::wasm_instant::WasmInstant;
use crate::runtime::timer::Timer;
use core::time::Duration;
use gloo_timers::future::TimeoutFuture;

#[derive(Clone, Debug, Default)]
pub struct WasmTimer;

impl Timer for WasmTimer {
    type Sleep = TimeoutFuture;
    type Instant = WasmInstant;

    fn sleep_future(&self, duration: Duration) -> Self::Sleep {
        TimeoutFuture::new(duration.as_millis() as u32)
    }

    fn now(&self) -> Self::Instant {
        WasmInstant::now()
    }
}

// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::impls::wasm::wasm_instant::WasmInstant;
use crate::runtime::impls::wasm::wasm_timer::WasmTimer;
use crate::runtime::runtime::Runtime;
use alloc::sync::Arc;
use parking_lot::Mutex;

#[derive(Debug)]
pub struct WasmRuntime;

impl Runtime for WasmRuntime {
    type Mutex<T: ?Sized> = Arc<Mutex<T>>;
    type Timer = WasmTimer;
    type Instant = WasmInstant;
}

// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::impls::wasm::wasm_runtime::WasmRuntime;
use crate::time::instant_timestamped::InstantTimestamped;

/// An [`InstantTimestamped`] for WASM: its timestamp is a `WasmInstant`, in milliseconds.
pub type WasmTimestamped<T> = InstantTimestamped<T, WasmRuntime>;

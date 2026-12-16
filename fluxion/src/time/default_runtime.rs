// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

#[cfg(all(
    not(all(feature = "runtime-tokio", not(target_arch = "wasm32"))),
    not(feature = "runtime-smol"),
    feature = "runtime-async-std"
))]
use crate::runtime::impls::async_std::AsyncStdRuntime;
#[cfg(all(
    not(all(feature = "runtime-tokio", not(target_arch = "wasm32"))),
    not(feature = "runtime-smol"),
    not(feature = "runtime-async-std"),
    feature = "runtime-embassy"
))]
use crate::runtime::impls::embassy::EmbassyRuntime;
#[cfg(all(
    not(all(feature = "runtime-tokio", not(target_arch = "wasm32"))),
    feature = "runtime-smol"
))]
use crate::runtime::impls::smol::SmolRuntime;
#[cfg(all(feature = "runtime-tokio", not(target_arch = "wasm32")))]
use crate::runtime::impls::tokio::TokioRuntime;
#[cfg(all(
    not(all(feature = "runtime-tokio", not(target_arch = "wasm32"))),
    not(feature = "runtime-smol"),
    not(feature = "runtime-async-std"),
    not(feature = "runtime-embassy"),
    feature = "runtime-wasm"
))]
use crate::runtime::impls::wasm::WasmRuntime;

#[cfg(all(feature = "runtime-tokio", not(target_arch = "wasm32")))]
pub type DefaultRuntime = TokioRuntime;

#[cfg(all(
    not(all(feature = "runtime-tokio", not(target_arch = "wasm32"))),
    feature = "runtime-smol"
))]
pub type DefaultRuntime = SmolRuntime;

#[cfg(all(
    not(all(feature = "runtime-tokio", not(target_arch = "wasm32"))),
    not(feature = "runtime-smol"),
    feature = "runtime-async-std"
))]
pub type DefaultRuntime = AsyncStdRuntime;

#[cfg(all(
    not(all(feature = "runtime-tokio", not(target_arch = "wasm32"))),
    not(feature = "runtime-smol"),
    not(feature = "runtime-async-std"),
    feature = "runtime-embassy"
))]
pub type DefaultRuntime = EmbassyRuntime;

#[cfg(all(
    not(all(feature = "runtime-tokio", not(target_arch = "wasm32"))),
    not(feature = "runtime-smol"),
    not(feature = "runtime-async-std"),
    not(feature = "runtime-embassy"),
    feature = "runtime-wasm"
))]
pub type DefaultRuntime = WasmRuntime;

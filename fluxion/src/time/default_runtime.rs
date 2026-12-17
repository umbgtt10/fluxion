// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

#[cfg(all(
    not(all(feature = "runtime-tokio", not(target_arch = "wasm32"))),
    not(feature = "runtime-smol"),
    feature = "runtime-async-std"
))]
use crate::runtime::impls::async_std::async_std_runtime::AsyncStdRuntime;
#[cfg(all(
    not(all(feature = "runtime-tokio", not(target_arch = "wasm32"))),
    not(feature = "runtime-smol"),
    not(feature = "runtime-async-std"),
    feature = "runtime-embassy"
))]
use crate::runtime::impls::embassy::embassy_runtime::EmbassyRuntime;
#[cfg(all(
    not(all(feature = "runtime-tokio", not(target_arch = "wasm32"))),
    feature = "runtime-smol"
))]
use crate::runtime::impls::smol::smol_runtime::SmolRuntime;
#[cfg(all(feature = "runtime-tokio", not(target_arch = "wasm32")))]
use crate::runtime::impls::tokio::tokio_runtime::TokioRuntime;
#[cfg(all(
    not(all(feature = "runtime-tokio", not(target_arch = "wasm32"))),
    not(feature = "runtime-smol"),
    not(feature = "runtime-async-std"),
    not(feature = "runtime-embassy"),
    all(feature = "runtime-wasm", target_arch = "wasm32")
))]
use crate::runtime::impls::wasm::wasm_runtime::WasmRuntime;

#[cfg(all(feature = "runtime-tokio", not(target_arch = "wasm32")))]
/// The runtime whose timer the time operators use: in this build, tokio's.
///
/// The enabled runtime features choose it by precedence: tokio (not on
/// `wasm32`), then smol, async-std, Embassy and WASM (on `wasm32` only).
pub type DefaultRuntime = TokioRuntime;

#[cfg(all(
    not(all(feature = "runtime-tokio", not(target_arch = "wasm32"))),
    feature = "runtime-smol"
))]
/// The runtime whose timer the time operators use: in this build, smol's.
///
/// The enabled runtime features choose it by precedence: tokio (not on
/// `wasm32`), then smol, async-std, Embassy and WASM (on `wasm32` only).
pub type DefaultRuntime = SmolRuntime;

#[cfg(all(
    not(all(feature = "runtime-tokio", not(target_arch = "wasm32"))),
    not(feature = "runtime-smol"),
    feature = "runtime-async-std"
))]
/// The runtime whose timer the time operators use: in this build, async-std's.
///
/// The enabled runtime features choose it by precedence: tokio (not on
/// `wasm32`), then smol, async-std, Embassy and WASM (on `wasm32` only).
pub type DefaultRuntime = AsyncStdRuntime;

#[cfg(all(
    not(all(feature = "runtime-tokio", not(target_arch = "wasm32"))),
    not(feature = "runtime-smol"),
    not(feature = "runtime-async-std"),
    feature = "runtime-embassy"
))]
/// The runtime whose timer the time operators use: in this build, Embassy's.
///
/// The enabled runtime features choose it by precedence: tokio (not on
/// `wasm32`), then smol, async-std, Embassy and WASM (on `wasm32` only).
pub type DefaultRuntime = EmbassyRuntime;

#[cfg(all(
    not(all(feature = "runtime-tokio", not(target_arch = "wasm32"))),
    not(feature = "runtime-smol"),
    not(feature = "runtime-async-std"),
    not(feature = "runtime-embassy"),
    all(feature = "runtime-wasm", target_arch = "wasm32")
))]
/// The runtime whose timer the time operators use: in this build, the WASM one.
///
/// The enabled runtime features choose it by precedence: tokio (not on
/// `wasm32`), then smol, async-std, Embassy and WASM (on `wasm32` only).
pub type DefaultRuntime = WasmRuntime;

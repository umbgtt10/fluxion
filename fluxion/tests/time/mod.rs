// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

#[cfg(all(feature = "runtime-tokio", not(target_arch = "wasm32")))]
pub mod debounce;

#[cfg(all(feature = "runtime-tokio", not(target_arch = "wasm32")))]
pub mod delay;

#[cfg(all(
    feature = "runtime-tokio",
    not(target_arch = "wasm32"),
    not(feature = "runtime-async-std"),
    not(feature = "runtime-smol")
))]
pub mod instant_timestamped_tests;

#[cfg(all(feature = "runtime-tokio", not(target_arch = "wasm32")))]
pub mod sample;

#[cfg(all(feature = "runtime-tokio", not(target_arch = "wasm32")))]
pub mod throttle;

#[cfg(all(feature = "runtime-tokio", not(target_arch = "wasm32")))]
pub mod timeout;

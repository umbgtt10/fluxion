// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

//! The time operators, one trait each: [`DebounceExt`], [`ThrottleExt`],
//! [`SampleExt`], [`DelayExt`] and [`TimeoutExt`].
//!
//! Their timers run on [`DefaultRuntime`], which the enabled runtime features
//! choose by precedence: tokio (not on `wasm32`), then smol, async-std, Embassy
//! and WASM (on `wasm32` only). Each operator's method says when its timer starts -- `sample` and
//! `timeout` start their first one at the first poll -- and none reads the
//! items' timestamps.
//!
//! The items must still be stamped with that runtime's instant,
//! `<DefaultRuntime as Runtime>::Instant`. [`InstantTimestamped`] is such an
//! item, and `TokioTimestamped` and its siblings name it for each runtime.
//!
//! [`DebounceExt`]: crate::time::debounce::debounce_ext::DebounceExt
//! [`ThrottleExt`]: crate::time::throttle::throttle_ext::ThrottleExt
//! [`SampleExt`]: crate::time::sample::sample_ext::SampleExt
//! [`DelayExt`]: crate::time::delay::delay_ext::DelayExt
//! [`TimeoutExt`]: crate::time::timeout::timeout_ext::TimeoutExt
//! [`DefaultRuntime`]: crate::time::default_runtime::DefaultRuntime
//! [`InstantTimestamped`]: crate::time::instant_timestamped::InstantTimestamped

pub mod instant_timestamped;

#[cfg(any(
    all(feature = "runtime-tokio", not(target_arch = "wasm32")),
    feature = "runtime-smol",
    feature = "runtime-async-std",
    feature = "runtime-embassy",
    all(feature = "runtime-wasm", target_arch = "wasm32")
))]
pub mod debounce;

#[cfg(any(
    all(feature = "runtime-tokio", not(target_arch = "wasm32")),
    feature = "runtime-smol",
    feature = "runtime-async-std",
    feature = "runtime-embassy",
    all(feature = "runtime-wasm", target_arch = "wasm32")
))]
pub mod delay;

#[cfg(any(
    all(feature = "runtime-tokio", not(target_arch = "wasm32")),
    feature = "runtime-smol",
    feature = "runtime-async-std",
    feature = "runtime-embassy",
    all(feature = "runtime-wasm", target_arch = "wasm32")
))]
pub mod sample;

#[cfg(any(
    all(feature = "runtime-tokio", not(target_arch = "wasm32")),
    feature = "runtime-smol",
    feature = "runtime-async-std",
    feature = "runtime-embassy",
    all(feature = "runtime-wasm", target_arch = "wasm32")
))]
pub mod throttle;

#[cfg(any(
    all(feature = "runtime-tokio", not(target_arch = "wasm32")),
    feature = "runtime-smol",
    feature = "runtime-async-std",
    feature = "runtime-embassy",
    all(feature = "runtime-wasm", target_arch = "wasm32")
))]
pub mod timeout;

#[cfg(any(
    all(feature = "runtime-tokio", not(target_arch = "wasm32")),
    feature = "runtime-smol",
    feature = "runtime-async-std",
    feature = "runtime-embassy",
    all(feature = "runtime-wasm", target_arch = "wasm32")
))]
pub mod default_runtime;

#[cfg(all(feature = "runtime-tokio", not(target_arch = "wasm32")))]
pub mod tokio_timestamped;

#[cfg(all(feature = "runtime-async-std", not(target_arch = "wasm32")))]
pub mod async_std_timestamped;

#[cfg(all(feature = "runtime-smol", not(target_arch = "wasm32")))]
pub mod smol_timestamped;

#[cfg(all(feature = "runtime-wasm", target_arch = "wasm32"))]
pub mod wasm_timestamped;

#[cfg(feature = "runtime-embassy")]
pub mod embassy_timestamped;

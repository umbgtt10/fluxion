// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

//! The runtime abstraction: what the time operators and the operators that
//! spawn need from a runtime.
//!
//! - [`Runtime`](runtime::Runtime) names a runtime's `Timer`, `Instant` and `Mutex`.
//! - [`Timer`](timer::Timer) makes a sleep future of a given duration and reads
//!   the current instant.
//! - [`MutexLike`](mutex_like::MutexLike) is a lock whose `lock` cannot fail.
//!
//! `impls` holds one adapter per runtime, each behind its feature: `tokio`,
//! `smol`, `async_std`, `embassy`, and `wasm` on `wasm32` only. The std runtimes
//! and WASM lock with `Arc<parking_lot::Mutex>`, Embassy with `Arc<spin::Mutex>`.
//! `fluxion_task` spawns on the enabled runtime; under Embassy alone it is
//! absent.

#[cfg(any(
    feature = "runtime-tokio",
    feature = "runtime-smol",
    feature = "runtime-async-std",
    target_arch = "wasm32"
))]
pub mod fluxion_task;
pub mod impls;
pub mod mutex_like;
#[allow(clippy::module_inception)]
pub mod runtime;
pub mod timer;

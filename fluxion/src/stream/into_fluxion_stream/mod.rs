// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

//! `into_fluxion_stream`: turns an `async_channel::Receiver` into a stream of `StreamItem`s.
//!
//! See [`IntoFluxionStream::into_fluxion_stream`](into_fluxion_stream::IntoFluxionStream::into_fluxion_stream).

#[allow(clippy::module_inception)]
#[cfg(any(
    all(feature = "runtime-tokio", not(target_arch = "wasm32")),
    feature = "runtime-smol",
    feature = "runtime-async-std",
    feature = "runtime-wasm",
    feature = "runtime-embassy",
    target_arch = "wasm32",
    feature = "alloc"
))]
pub mod into_fluxion_stream;

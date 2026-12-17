// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

//! Emits a value once its source has been quiet for a given duration.
//! See [`DebounceExt::debounce`](debounce_ext::DebounceExt::debounce).

#[cfg(any(
    all(feature = "runtime-tokio", not(target_arch = "wasm32")),
    feature = "runtime-smol",
    feature = "runtime-async-std",
    feature = "runtime-embassy",
    all(feature = "runtime-wasm", target_arch = "wasm32")
))]
pub mod debounce_ext;
#[cfg(any(
    all(feature = "runtime-tokio", not(target_arch = "wasm32")),
    feature = "runtime-smol",
    feature = "runtime-async-std",
    feature = "runtime-embassy",
    all(feature = "runtime-wasm", target_arch = "wasm32")
))]
pub mod debounce_stream;

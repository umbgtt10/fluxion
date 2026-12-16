// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

// What the time operators' Embassy tests need, compiled only with no other runtime
// on.
#![cfg_attr(
    all(
        feature = "runtime-embassy",
        not(feature = "runtime-tokio"),
        not(feature = "runtime-smol"),
        not(feature = "runtime-async-std")
    ),
    allow(internal_features)
)]
#![cfg_attr(
    all(
        feature = "runtime-embassy",
        not(feature = "runtime-tokio"),
        not(feature = "runtime-smol"),
        not(feature = "runtime-async-std")
    ),
    feature(impl_trait_in_assoc_type)
)]

// The README's examples, the operators' tests, the subscriptions' and the
// ordered merge's ran with a multi-threaded runtime on, tokio by default or smol
// or async-std alone; the time operators' gate each runtime themselves.
#[cfg(any(
    feature = "runtime-tokio",
    feature = "runtime-smol",
    feature = "runtime-async-std"
))]
pub mod example1_functional;
#[cfg(any(
    feature = "runtime-tokio",
    feature = "runtime-smol",
    feature = "runtime-async-std"
))]
pub mod example2_composition;
#[cfg(any(
    feature = "runtime-tokio",
    feature = "runtime-smol",
    feature = "runtime-async-std"
))]
pub mod example3_merge_with;
#[cfg(any(
    feature = "runtime-tokio",
    feature = "runtime-smol",
    feature = "runtime-async-std"
))]
pub mod exec;
#[cfg(any(
    feature = "runtime-tokio",
    feature = "runtime-smol",
    feature = "runtime-async-std"
))]
pub mod ordered_merge;
pub mod runtime;
#[cfg(any(
    feature = "runtime-tokio",
    feature = "runtime-smol",
    feature = "runtime-async-std"
))]
pub mod stream;
pub mod time;

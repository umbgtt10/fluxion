// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

#[cfg(all(feature = "multi-threaded", not(target_arch = "wasm32")))]
pub trait MaybeSync: Sync {}

#[cfg(all(feature = "multi-threaded", not(target_arch = "wasm32")))]
impl<T: Sync + ?Sized> MaybeSync for T {}

#[cfg(not(all(feature = "multi-threaded", not(target_arch = "wasm32"))))]
pub trait MaybeSync {}

#[cfg(not(all(feature = "multi-threaded", not(target_arch = "wasm32"))))]
impl<T: ?Sized> MaybeSync for T {}

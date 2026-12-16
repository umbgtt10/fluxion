// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

#[cfg(all(feature = "multi-threaded", not(target_arch = "wasm32")))]
pub trait MaybeSend: Send {}

#[cfg(all(feature = "multi-threaded", not(target_arch = "wasm32")))]
impl<T: Send + ?Sized> MaybeSend for T {}

#[cfg(not(all(feature = "multi-threaded", not(target_arch = "wasm32"))))]
pub trait MaybeSend {}

#[cfg(not(all(feature = "multi-threaded", not(target_arch = "wasm32"))))]
impl<T: ?Sized> MaybeSend for T {}

// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

pub mod async_std;
pub mod common;
pub mod embassy;
pub mod smol;

#[cfg(not(target_arch = "wasm32"))]
pub mod tokio;

#[cfg(target_arch = "wasm32")]
pub mod wasm;

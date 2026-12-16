// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

//! `share`: reads a stream once, on a spawned task, and hands each item to every subscriber.
//!
//! See [`ShareExt::share`](share_ext::ShareExt::share).

pub mod fluxion_shared;
pub mod share_ext;

// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

//! Emits the latest value of every stream, each time one of them emits, once all have.
//! See [`CombineLatestExt::combine_latest`](combine_latest_ext::CombineLatestExt::combine_latest).

pub mod combine_latest_ext;
pub mod intermediate_state;

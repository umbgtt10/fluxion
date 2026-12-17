// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

//! Emits, for each value of a stream, a selector's result over it and another stream's latest value.
//! See [`WithLatestFromExt::with_latest_from`](with_latest_from_ext::WithLatestFromExt::with_latest_from).

pub mod intermediate_state;
pub mod with_latest_from_ext;

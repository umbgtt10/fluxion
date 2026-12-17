// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

//! Runs an async handler, on a spawned task, on the latest item of a stream.
//! See [`SubscribeLatestExt::subscribe_latest`](subscribe_latest_ext::SubscribeLatestExt::subscribe_latest).

pub mod subscribe_latest_context;
pub mod subscribe_latest_ext;

// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::impls::async_std::async_std_runtime::AsyncStdRuntime;
use crate::time::instant_timestamped::InstantTimestamped;

/// An [`InstantTimestamped`] for async-std: its timestamp is a `std::time::Instant`.
pub type AsyncStdTimestamped<T> = InstantTimestamped<T, AsyncStdRuntime>;

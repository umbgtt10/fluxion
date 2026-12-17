// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::impls::smol::smol_runtime::SmolRuntime;
use crate::time::instant_timestamped::InstantTimestamped;

/// An [`InstantTimestamped`] for smol: its timestamp is a `std::time::Instant`.
pub type SmolTimestamped<T> = InstantTimestamped<T, SmolRuntime>;

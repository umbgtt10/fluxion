// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::impls::tokio::tokio_runtime::TokioRuntime;
use crate::time::instant_timestamped::InstantTimestamped;

pub type TokioTimestamped<T> = InstantTimestamped<T, TokioRuntime>;

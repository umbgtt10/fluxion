// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use std::time::Duration;

// The time a time limit is counted in: a runner polls once per tick, so a test
// can count ticks without waiting for them.
pub trait Ticker {
    fn period(&self) -> Duration;

    fn tick(&self);
}

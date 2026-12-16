// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::impls::async_std::async_std_timer::AsyncStdTimer;
use crate::runtime::runtime::Runtime;
use parking_lot::Mutex;
use std::sync::Arc;
use std::time::Instant;

#[derive(Debug)]
pub struct AsyncStdRuntime;

impl Runtime for AsyncStdRuntime {
    type Mutex<T: ?Sized> = Arc<Mutex<T>>;
    type Timer = AsyncStdTimer;
    type Instant = Instant;
}

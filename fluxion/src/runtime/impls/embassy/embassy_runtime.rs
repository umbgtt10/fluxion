// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::impls::embassy::embassy_instant::EmbassyInstant;
use crate::runtime::impls::embassy::embassy_timer::EmbassyTimer;
use crate::runtime::mutex_like::MutexLike;
use crate::runtime::runtime::Runtime;
use alloc::sync::Arc;
use spin::{Mutex, MutexGuard};

impl<T: ?Sized> MutexLike<T> for Arc<Mutex<T>> {
    type Guard<'a>
        = MutexGuard<'a, T>
    where
        Self: 'a,
        T: 'a;

    fn new(value: T) -> Self
    where
        T: Sized,
    {
        Arc::new(Mutex::new(value))
    }

    fn lock(&self) -> Self::Guard<'_> {
        (**self).lock()
    }
}

#[derive(Debug)]
pub struct EmbassyRuntime;

impl Runtime for EmbassyRuntime {
    type Mutex<T: ?Sized> = Arc<Mutex<T>>;
    type Timer = EmbassyTimer;
    type Instant = EmbassyInstant;
}

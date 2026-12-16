// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use core::ops::DerefMut;
#[cfg(feature = "std")]
use parking_lot::Mutex;
#[cfg(not(feature = "std"))]
use spin::Mutex;

/// The mutex fluxion's operators share their state through: parking_lot's with `std`, spin's without.
#[derive(Debug, Default)]
pub struct FluxionMutex<T> {
    inner: Mutex<T>,
}

impl<T> FluxionMutex<T> {
    /// Creates a mutex holding `value`.
    pub fn new(value: T) -> Self {
        Self {
            inner: Mutex::new(value),
        }
    }

    /// Locks the mutex, waiting until it is free; the value is released when the guard is dropped.
    pub fn lock(&self) -> impl DerefMut<Target = T> + '_ {
        self.inner.lock()
    }
}

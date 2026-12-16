// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::timestamped::Timestamped;
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct BenchValue<T> {
    value: T,
    timestamp: u64,
}

impl<T> BenchValue<T> {
    pub fn new(value: T) -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(1);
        Self {
            value,
            timestamp: COUNTER.fetch_add(1, Ordering::Relaxed),
        }
    }
}

impl<T> HasTimestamp for BenchValue<T> {
    type Timestamp = u64;

    fn timestamp(&self) -> Self::Timestamp {
        self.timestamp
    }
}

impl<T: Clone> Timestamped for BenchValue<T> {
    type Inner = T;

    fn into_inner(self) -> Self::Inner {
        self.value
    }

    fn with_timestamp(value: Self::Inner, timestamp: Self::Timestamp) -> Self {
        Self { value, timestamp }
    }
}

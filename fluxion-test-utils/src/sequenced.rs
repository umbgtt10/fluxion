// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::timestamped::Timestamped;
use std::sync::atomic::{AtomicU64, Ordering::SeqCst};

static GLOBAL_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Sequenced<T> {
    timestamp: u64,
    value: T,
}

impl<T> Sequenced<T> {
    pub fn new(value: T) -> Self {
        Self {
            value,
            timestamp: GLOBAL_SEQUENCE.fetch_add(1, SeqCst),
        }
    }

    pub fn with_timestamp(value: T, timestamp: u64) -> Self {
        Self { value, timestamp }
    }

    pub fn into_inner(self) -> T {
        self.value
    }

    pub fn value(&self) -> &T {
        &self.value
    }
}

impl<T> From<(T, u64)> for Sequenced<T> {
    fn from((value, timestamp): (T, u64)) -> Self {
        Self { value, timestamp }
    }
}

impl<T> HasTimestamp for Sequenced<T>
where
    T: Clone + Send + Sync + 'static,
{
    type Timestamp = u64;

    fn timestamp(&self) -> Self::Timestamp {
        self.timestamp
    }
}

impl<T> Timestamped for Sequenced<T>
where
    T: Clone + Send + Sync + 'static,
{
    type Inner = T;

    fn into_inner(self) -> Self::Inner {
        Self::into_inner(self)
    }

    fn with_timestamp(value: Self::Inner, timestamp: Self::Timestamp) -> Self {
        Self::with_timestamp(value, timestamp)
    }
}

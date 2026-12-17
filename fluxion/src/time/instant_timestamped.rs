// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::runtime::Runtime;
use core::cmp::Ordering;
use core::fmt::Debug;
use core::ops::Deref;
use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::timestamped::Timestamped;

/// A value stamped with an instant of runtime `R`'s clock: the item the time
/// operators take.
///
/// The time operators require the items' timestamp to be
/// `<DefaultRuntime as Runtime>::Instant`, which `InstantTimestamped<T, DefaultRuntime>`
/// has; `TokioTimestamped`, `SmolTimestamped`, `AsyncStdTimestamped`,
/// `EmbassyTimestamped` and `WasmTimestamped` name it for each runtime. The
/// stamp is the caller's, given to [`new`](Self::new), usually from the
/// runtime's [`Timer::now`](crate::runtime::timer::Timer::now).
///
/// It orders by timestamp, then by value, and two items are `==` when their
/// timestamps and their values are. It dereferences to the value.
#[derive(Debug)]
pub struct InstantTimestamped<T, R: Runtime> {
    value: T,
    timestamp: R::Instant,
}

impl<T, R: Runtime> Clone for InstantTimestamped<T, R>
where
    T: Clone,
{
    fn clone(&self) -> Self {
        Self {
            value: self.value.clone(),
            timestamp: self.timestamp,
        }
    }
}

impl<T, R: Runtime> InstantTimestamped<T, R> {
    /// Stamps `value` with `timestamp`.
    pub fn new(value: T, timestamp: R::Instant) -> Self {
        Self { value, timestamp }
    }

    /// The value, without its timestamp.
    pub fn value(&self) -> &T {
        &self.value
    }
}

impl<T, R: Runtime> HasTimestamp for InstantTimestamped<T, R> {
    type Timestamp = R::Instant;

    fn timestamp(&self) -> Self::Timestamp {
        self.timestamp
    }
}

impl<T, R: Runtime> Timestamped for InstantTimestamped<T, R>
where
    T: Clone,
{
    type Inner = T;

    fn into_inner(self) -> Self::Inner {
        self.value
    }

    fn with_timestamp(inner: Self::Inner, timestamp: Self::Timestamp) -> Self {
        Self::new(inner, timestamp)
    }
}

impl<T, R: Runtime> PartialEq for InstantTimestamped<T, R>
where
    T: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        self.timestamp == other.timestamp && self.value == other.value
    }
}

impl<T, R: Runtime> Eq for InstantTimestamped<T, R> where T: Eq {}

impl<T, R: Runtime> PartialOrd for InstantTimestamped<T, R>
where
    T: PartialOrd,
{
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match self.timestamp.partial_cmp(&other.timestamp) {
            Some(Ordering::Equal) => self.value.partial_cmp(&other.value),
            ordering => ordering,
        }
    }
}

impl<T, R: Runtime> Ord for InstantTimestamped<T, R>
where
    T: Ord,
{
    fn cmp(&self, other: &Self) -> Ordering {
        self.timestamp
            .cmp(&other.timestamp)
            .then_with(|| self.value.cmp(&other.value))
    }
}

impl<T, R: Runtime> Deref for InstantTimestamped<T, R> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

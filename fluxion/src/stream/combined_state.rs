// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use alloc::vec::Vec;
use core::fmt::Debug;
use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::timestamped::Timestamped;

/// State container holding the latest values from multiple combined streams.
///
/// Used by operators that combine multiple streams such as [`combine_latest`](crate::stream::combine_latest::combine_latest_ext::CombineLatestExt::combine_latest),
/// [`with_latest_from`](crate::stream::with_latest_from::with_latest_from_ext::WithLatestFromExt::with_latest_from), and
/// [`emit_when`](crate::stream::emit_when::emit_when_ext::EmitWhenExt::emit_when).
///
/// Each value is paired with its original timestamp, enabling detection of
/// transient states when combining multiple subscribers from the same shared source.
///
/// # Examples
///
/// ```
/// use fluxion_rx::stream::combined_state::CombinedState;
///
/// let state = CombinedState::new(vec![(1, 100u64), (2, 100u64), (3, 100u64)], 100u64);
/// assert_eq!(state.values().len(), 3);
/// assert_eq!(state.values()[0], 1);
/// // All timestamps match - this is a stable state
/// assert!(state.timestamps().iter().all(|ts| *ts == 100));
/// ```
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CombinedState<V, TS = u64>
where
    V: Clone + Debug + Ord,
    TS: Clone + Debug + Ord,
{
    /// Values paired with their individual timestamps
    state: Vec<(V, TS)>,
    /// The maximum timestamp (for Timestamped trait compatibility)
    timestamp: TS,
}

impl<V, TS> CombinedState<V, TS>
where
    V: Clone + Debug + Ord,
    TS: Clone + Debug + Ord,
{
    /// Creates a new CombinedState with the given vector of value-timestamp pairs and max timestamp.
    pub fn new(state: Vec<(V, TS)>, timestamp: TS) -> Self {
        Self { state, timestamp }
    }

    /// Returns true if there are no streams in the combined state.
    pub fn is_empty(&self) -> bool {
        self.state.is_empty()
    }

    /// Returns the number of streams in the combined state.
    pub fn len(&self) -> usize {
        self.state.len()
    }

    /// Returns a slice of the raw value-timestamp pairs.
    pub fn pairs(&self) -> &[(V, TS)] {
        &self.state
    }

    /// Returns the values as a vector of timestamps.
    ///
    pub fn timestamps(&self) -> Vec<TS> {
        self.state.iter().map(|(_, ts)| ts.clone()).collect()
    }

    /// Returns the values as a vector.
    ///
    /// If you need access to individual timestamps, use [`pairs()`](Self::pairs) or
    /// [`timestamps()`](Self::timestamps) instead.
    pub fn values(&self) -> Vec<V> {
        self.state.iter().map(|(v, _)| v.clone()).collect()
    }
}

impl<V, TS> HasTimestamp for CombinedState<V, TS>
where
    V: Clone + Debug + Ord,
    TS: Clone + Debug + Ord + Copy + Send + Sync,
{
    type Timestamp = TS;

    fn timestamp(&self) -> Self::Timestamp {
        self.timestamp
    }
}

impl<V, TS> Timestamped for CombinedState<V, TS>
where
    V: Clone + Debug + Ord,
    TS: Clone + Debug + Ord + Copy + Send + Sync,
{
    type Inner = Self;

    fn with_timestamp(value: Self::Inner, timestamp: Self::Timestamp) -> Self {
        Self {
            state: value.state,
            timestamp,
        }
    }

    fn into_inner(self) -> Self::Inner {
        self
    }
}

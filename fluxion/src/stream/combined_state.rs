// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use alloc::vec::Vec;
use core::fmt::Debug;
use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::timestamped::Timestamped;

/// The latest value of each combined stream, each with its own timestamp.
///
/// [`combine_latest`](crate::stream::combine_latest::combine_latest_ext::CombineLatestExt::combine_latest)
/// emits it; the selector of
/// [`with_latest_from`](crate::stream::with_latest_from::with_latest_from_ext::WithLatestFromExt::with_latest_from)
/// and the filter of [`emit_when`](crate::stream::emit_when::emit_when_ext::EmitWhenExt::emit_when)
/// receive it. The values are in the order of the streams, the stream the operator was called on
/// first. The state's own timestamp, which [`HasTimestamp::timestamp`] returns, is the timestamp
/// of the item whose arrival produced it -- not necessarily the largest of the pairs. As a
/// [`Timestamped`] item it is its own inner value.
///
/// It orders by its timestamp, then by its values, so a merge further down a pipeline emits
/// the states ready together in timestamp order.
///
/// # Example
///
/// ```
/// use fluxion_core::has_timestamp::HasTimestamp;
/// use fluxion_rx::stream::combined_state::CombinedState;
///
/// let state = CombinedState::new(vec![(1, 100_u64), (2, 105_u64), (3, 95_u64)], 105_u64);
///
/// assert_eq!(state.len(), 3);
/// assert_eq!(state.values(), vec![1, 2, 3]);
/// assert_eq!(state.timestamps(), vec![100, 105, 95]);
/// assert_eq!(state.timestamp(), 105);
/// ```
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CombinedState<V, TS = u64>
where
    V: Clone + Debug + Ord,
    TS: Clone + Debug + Ord,
{
    /// The timestamp of the item whose arrival produced this state; declared first, so the
    /// derived order compares it first.
    timestamp: TS,
    /// The values, one per stream, each with its own timestamp.
    state: Vec<(V, TS)>,
}

impl<V, TS> CombinedState<V, TS>
where
    V: Clone + Debug + Ord,
    TS: Clone + Debug + Ord,
{
    /// A state of the given value-timestamp pairs, one per stream, carrying `timestamp`.
    pub fn new(state: Vec<(V, TS)>, timestamp: TS) -> Self {
        Self { state, timestamp }
    }

    /// Whether the state holds no value.
    pub fn is_empty(&self) -> bool {
        self.state.is_empty()
    }

    /// The number of values: one per combined stream.
    pub fn len(&self) -> usize {
        self.state.len()
    }

    /// The values, each with its own timestamp, in the order of the streams.
    ///
    /// # Example
    ///
    /// ```
    /// use fluxion_rx::stream::combined_state::CombinedState;
    ///
    /// let state = CombinedState::new(vec![("open", 7_u64), ("72%", 9_u64)], 9_u64);
    ///
    /// assert_eq!(state.pairs(), &[("open", 7), ("72%", 9)]);
    /// ```
    pub fn pairs(&self) -> &[(V, TS)] {
        &self.state
    }

    /// The values' own timestamps, in the order of the streams.
    pub fn timestamps(&self) -> Vec<TS> {
        self.state.iter().map(|(_, ts)| ts.clone()).collect()
    }

    /// The values, in the order of the streams, without their timestamps.
    ///
    /// [`pairs`](Self::pairs) and [`timestamps`](Self::timestamps) give the timestamps.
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

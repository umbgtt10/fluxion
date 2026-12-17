// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::stream::merge_with::deferred_apply::DeferredApply;
use alloc::boxed::Box;
use core::cmp::Ordering;
use fluxion_core::fluxion_mutex::FluxionMutex;
use fluxion_core::timestamped::Timestamped;

/// A value inside a [`MergedStream`](crate::stream::merge_with::merged_stream::MergedStream)'s
/// merge: its timestamp, and the update that produces the emitted item.
///
/// It compares and orders by its timestamp alone, so the merge emits the values ready together
/// smallest timestamp first. [`resolve`](DeferredValue::resolve) makes the update as the value
/// leaves.
///
/// # Example
///
/// ```
/// use fluxion_core::fluxion_mutex::FluxionMutex;
/// use fluxion_rx::stream::merge_with::deferred_value::DeferredValue;
/// use fluxion_test_utils::sequenced::Sequenced;
///
/// let state = FluxionMutex::new(1);
/// let earlier = DeferredValue::<i32, Sequenced<i32>>::new(
///     3,
///     Box::new(|state: &FluxionMutex<i32>| {
///         let mut total = state.lock();
///         *total += 1;
///         *total
///     }),
/// );
/// let later = DeferredValue::<i32, Sequenced<i32>>::new(7, Box::new(|_: &FluxionMutex<i32>| 0));
///
/// assert!(earlier < later);
/// assert_eq!(earlier.resolve(&state), Sequenced::with_timestamp(2, 3));
/// ```
pub struct DeferredValue<State, Item: Timestamped> {
    timestamp: Item::Timestamp,
    update: Box<dyn DeferredApply<State, Item::Inner>>,
}

impl<State, Item: Timestamped> DeferredValue<State, Item> {
    /// A value stamped `timestamp`, whose emitted item `update` produces.
    pub fn new(
        timestamp: Item::Timestamp,
        update: Box<dyn DeferredApply<State, Item::Inner>>,
    ) -> Self {
        Self { timestamp, update }
    }

    /// Makes the update to `state` and returns its result, stamped with the value's timestamp.
    pub fn resolve(self, state: &FluxionMutex<State>) -> Item {
        Item::with_timestamp(self.update.apply(state), self.timestamp)
    }
}

impl<State, Item: Timestamped> PartialEq for DeferredValue<State, Item> {
    fn eq(&self, other: &Self) -> bool {
        self.timestamp == other.timestamp
    }
}

impl<State, Item: Timestamped> Eq for DeferredValue<State, Item> {}

impl<State, Item: Timestamped> PartialOrd for DeferredValue<State, Item> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<State, Item: Timestamped> Ord for DeferredValue<State, Item> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.timestamp.cmp(&other.timestamp)
    }
}

impl<State, Item: Timestamped> Unpin for DeferredValue<State, Item> {}

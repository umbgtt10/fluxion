// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::timestamped::Timestamped;

/// A value paired with the value before it: the item
/// [`combine_with_previous`](crate::stream::combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt::combine_with_previous)
/// emits.
///
/// Its timestamp is `current`'s. As a [`Timestamped`] item it stands for `current` alone:
/// `into_inner` returns `current`'s inner value and drops `previous`, and `with_timestamp` builds
/// one with no `previous`. It orders by `current`, then by `previous`: for items that order by
/// their timestamp, as fluxion's own do, that is the order of the timestamps.
///
/// # Example
///
/// ```
/// use fluxion_core::has_timestamp::HasTimestamp;
/// use fluxion_core::timestamped::Timestamped;
/// use fluxion_rx::stream::with_previous::WithPrevious;
/// use fluxion_test_utils::sequenced::Sequenced;
///
/// let before = Sequenced::with_timestamp(1, 10);
/// let now = Sequenced::with_timestamp(2, 20);
/// let pair = WithPrevious::new(Some(before.clone()), now.clone());
///
/// assert!(pair.has_previous());
/// assert_eq!(pair.previous(), Some(&before));
/// assert_eq!(pair.current(), &now);
/// assert_eq!(pair.timestamp(), 20);
/// assert_eq!(pair.into_inner(), 2);
/// ```
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct WithPrevious<T> {
    current: T,
    previous: Option<T>,
}

impl<T> WithPrevious<T> {
    /// A pair of `current` and the value before it, `None` for the first value.
    pub fn new(previous: Option<T>, current: T) -> Self {
        Self { current, previous }
    }

    /// The value this pair was emitted for.
    pub fn current(&self) -> &T {
        &self.current
    }

    /// Whether a value came before `current`: `false` for the first value.
    pub fn has_previous(&self) -> bool {
        self.previous.is_some()
    }

    /// The value before `current`, `None` for the first value.
    pub fn previous(&self) -> Option<&T> {
        self.previous.as_ref()
    }
}

impl<T: Timestamped> HasTimestamp for WithPrevious<T> {
    type Timestamp = T::Timestamp;

    fn timestamp(&self) -> Self::Timestamp {
        self.current.timestamp()
    }
}

impl<T: Timestamped> Timestamped for WithPrevious<T> {
    type Inner = T::Inner;

    fn with_timestamp(value: Self::Inner, timestamp: Self::Timestamp) -> Self {
        Self {
            previous: None,
            current: T::with_timestamp(value, timestamp),
        }
    }

    fn into_inner(self) -> Self::Inner {
        self.current.into_inner()
    }
}

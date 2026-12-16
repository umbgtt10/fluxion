// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use core::cmp::Ordering;
use core::fmt::Debug;
use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::timestamped::Timestamped;

/// A value of either input of
/// [`take_while_with`](crate::stream::take_while_with::take_while_ext::TakeWhileExt::take_while_with),
/// ordered by its timestamp alone.
#[derive(Clone, Debug)]
pub enum TakeWhileItem<TItem, TFilter>
where
    TItem: HasTimestamp,
{
    Source(TItem),
    Filter(TFilter),
}

impl<TItem, TFilter> HasTimestamp for TakeWhileItem<TItem, TFilter>
where
    TItem: HasTimestamp,
    TFilter: HasTimestamp<Timestamp = TItem::Timestamp>,
{
    type Timestamp = TItem::Timestamp;

    fn timestamp(&self) -> Self::Timestamp {
        match self {
            Self::Source(s) => s.timestamp(),
            Self::Filter(f) => f.timestamp(),
        }
    }
}

impl<TItem, TFilter> Unpin for TakeWhileItem<TItem, TFilter> where TItem: HasTimestamp {}

impl<TItem, TFilter> PartialEq for TakeWhileItem<TItem, TFilter>
where
    TItem: HasTimestamp,
    TFilter: HasTimestamp<Timestamp = TItem::Timestamp>,
{
    fn eq(&self, other: &Self) -> bool {
        self.timestamp() == other.timestamp()
    }
}

impl<TItem, TFilter> Eq for TakeWhileItem<TItem, TFilter>
where
    TItem: HasTimestamp,
    TFilter: HasTimestamp<Timestamp = TItem::Timestamp>,
{
}

impl<TItem, TFilter> PartialOrd for TakeWhileItem<TItem, TFilter>
where
    TItem: HasTimestamp,
    TFilter: HasTimestamp<Timestamp = TItem::Timestamp>,
{
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<TItem, TFilter> Ord for TakeWhileItem<TItem, TFilter>
where
    TItem: HasTimestamp,
    TFilter: HasTimestamp<Timestamp = TItem::Timestamp>,
{
    fn cmp(&self, other: &Self) -> Ordering {
        self.timestamp().cmp(&other.timestamp())
    }
}

impl<TItem, TFilter> Timestamped for TakeWhileItem<TItem, TFilter>
where
    TItem: HasTimestamp + Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    TFilter: HasTimestamp<Timestamp = TItem::Timestamp>
        + Clone
        + Debug
        + Ord
        + Unpin
        + MaybeSend
        + MaybeSync
        + 'static,
{
    type Inner = Self;

    fn with_timestamp(value: Self::Inner, _timestamp: Self::Timestamp) -> Self {
        value
    }

    fn into_inner(self) -> Self::Inner {
        self
    }
}

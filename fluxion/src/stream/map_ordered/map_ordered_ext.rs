// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use core::fmt::Debug;
use fluxion_core::fluxion::Fluxion;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use futures::{Stream, StreamExt};

pub trait MapOrderedExt<T>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    fn map_ordered<U, F>(self, f: F) -> impl Stream<Item = StreamItem<U>> + MaybeSend + MaybeSync
    where
        Self: Unpin + MaybeSend + MaybeSync + 'static,
        U: Fluxion,
        U::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
        U::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
        F: FnMut(T) -> U + MaybeSend + MaybeSync + 'static;
}

impl<S, T> MapOrderedExt<T> for S
where
    S: Stream<Item = StreamItem<T>>,
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    fn map_ordered<U, F>(
        self,
        mut f: F,
    ) -> impl Stream<Item = StreamItem<U>> + MaybeSend + MaybeSync
    where
        Self: Unpin + MaybeSend + MaybeSync + 'static,
        U: Fluxion,
        U::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
        U::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
        F: FnMut(T) -> U + MaybeSend + MaybeSync + 'static,
    {
        self.map(move |item| item.map(&mut f))
    }
}

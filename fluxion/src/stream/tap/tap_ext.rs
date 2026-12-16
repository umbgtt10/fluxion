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

pub trait TapExt<T>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + 'static + MaybeSend + MaybeSync,
    T::Timestamp: Debug + Ord + Copy + 'static + MaybeSend + MaybeSync,
{
    fn tap<F>(self, f: F) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync
    where
        Self: Unpin + 'static + MaybeSend + MaybeSync,
        F: FnMut(&T::Inner) + 'static + MaybeSend + MaybeSync;
}

impl<S, T> TapExt<T> for S
where
    S: Stream<Item = StreamItem<T>> + Unpin + 'static + MaybeSend + MaybeSync,
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + 'static + MaybeSend + MaybeSync,
    T::Timestamp: Debug + Ord + Copy + 'static + MaybeSend + MaybeSync,
{
    fn tap<F>(self, mut f: F) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync
    where
        Self: Unpin + 'static + MaybeSend + MaybeSync,
        F: FnMut(&T::Inner) + 'static + MaybeSend + MaybeSync,
    {
        self.map(move |item| {
            if let StreamItem::Value(value) = &item {
                f(&value.clone().into_inner());
            }
            item
        })
    }
}

// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use alloc::sync::Arc;
use core::fmt::Debug;
use fluxion_core::fluxion::Fluxion;
use fluxion_core::fluxion_mutex::FluxionMutex;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use futures::{future::ready, Stream, StreamExt};

pub trait ScanOrderedExt<T>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    fn scan_ordered<Out, Acc, F>(
        self,
        initial: Acc,
        accumulator: F,
    ) -> impl Stream<Item = StreamItem<Out>>
    where
        Acc: MaybeSend + MaybeSync + 'static,
        Out: Fluxion,
        Out::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
        Out::Timestamp: From<T::Timestamp> + Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
        F: FnMut(&mut Acc, &T::Inner) -> Out::Inner + MaybeSend + MaybeSync + 'static;
}

impl<T, S> ScanOrderedExt<T> for S
where
    S: Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync + Sized + 'static,
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    fn scan_ordered<Out, Acc, F>(
        self,
        initial: Acc,
        accumulator: F,
    ) -> impl Stream<Item = StreamItem<Out>>
    where
        Acc: MaybeSend + MaybeSync + 'static,
        Out: Fluxion,
        Out::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
        Out::Timestamp: From<T::Timestamp> + Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
        F: FnMut(&mut Acc, &T::Inner) -> Out::Inner + MaybeSend + MaybeSync + 'static,
    {
        let state = Arc::new(FluxionMutex::new((initial, accumulator)));

        let result = self.then(move |item| {
            let state = Arc::clone(&state);
            ready(match item {
                StreamItem::Value(value) => {
                    let timestamp = value.timestamp();
                    let inner = value.into_inner();

                    let mut guard = state.lock();
                    let (acc, ref mut f) = &mut *guard;
                    let output = f(acc, &inner);
                    StreamItem::Value(Out::with_timestamp(output, timestamp.into()))
                }
                StreamItem::Error(e) => StreamItem::Error(e),
            })
        });

        result
    }
}

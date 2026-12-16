// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::fmt::Debug;
use core::mem::take;
use fluxion_core::fluxion::Fluxion;
use fluxion_core::fluxion_mutex::FluxionMutex;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use futures::{future::ready, stream::once, Stream, StreamExt};

pub trait WindowByCountExt<T>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + 'static + MaybeSend + MaybeSync,
    T::Timestamp: Debug + Ord + Copy + 'static + MaybeSend + MaybeSync,
{
    fn window_by_count<Out>(
        self,
        n: usize,
    ) -> impl Stream<Item = StreamItem<Out>> + MaybeSend + MaybeSync
    where
        Out: Fluxion<Inner = Vec<T::Inner>>,
        Out::Inner: Clone + Debug + Ord + Unpin + 'static + MaybeSend + MaybeSync,
        Out::Timestamp: From<T::Timestamp> + Debug + Ord + Copy + 'static + MaybeSend + MaybeSync;
}

impl<S, T> WindowByCountExt<T> for S
where
    S: Stream<Item = StreamItem<T>> + 'static + MaybeSend + MaybeSync,
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + 'static + MaybeSend + MaybeSync,
    T::Timestamp: Debug + Ord + Copy + 'static + MaybeSend + MaybeSync,
{
    fn window_by_count<Out>(
        self,
        n: usize,
    ) -> impl Stream<Item = StreamItem<Out>> + MaybeSend + MaybeSync
    where
        Out: Fluxion<Inner = Vec<T::Inner>>,
        Out::Inner: Clone + Debug + Ord + Unpin + 'static + MaybeSend + MaybeSync,
        Out::Timestamp: From<T::Timestamp> + Debug + Ord + Copy + 'static + MaybeSend + MaybeSync,
    {
        assert!(n >= 1, "window_by_count: window size must be at least 1");

        let state = Arc::new(FluxionMutex::new((
            Vec::with_capacity(n),
            None::<T::Timestamp>,
        )));

        let window_size = n;
        let state_clone = Arc::clone(&state);

        let main_stream = self.filter_map(move |item| {
            let state = Arc::clone(&state_clone);
            let window_size = window_size;

            ready(match item {
                StreamItem::Value(value) => {
                    let timestamp = value.timestamp();
                    let inner = value.into_inner();

                    let mut guard = state.lock();
                    let (buffer, last_ts) = &mut *guard;

                    buffer.push(inner);
                    *last_ts = Some(timestamp);

                    if buffer.len() >= window_size {
                        let window = take(buffer);
                        *buffer = Vec::with_capacity(window_size);
                        let ts = last_ts.take().expect("timestamp must exist");
                        Some(StreamItem::Value(Out::with_timestamp(window, ts.into())))
                    } else {
                        None
                    }
                }
                StreamItem::Error(e) => {
                    let mut guard = state.lock();
                    let (buffer, last_ts) = &mut *guard;
                    buffer.clear();
                    *last_ts = None;
                    Some(StreamItem::Error(e))
                }
            })
        });

        let final_state = state;
        let flush_stream = once(async move {
            let mut guard = final_state.lock();
            let (buffer, last_ts) = &mut *guard;

            if !buffer.is_empty() {
                let window = take(buffer);
                let ts = last_ts
                    .take()
                    .expect("timestamp must exist for partial window");
                Some(StreamItem::Value(Out::with_timestamp(window, ts.into())))
            } else {
                None
            }
        })
        .filter_map(ready);

        Box::pin(main_stream.chain(flush_stream))
    }
}

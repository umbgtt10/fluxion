// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::ordered_merge::indexed_ordered_merge::IndexedOrderedMerge;
use crate::stream::combine_latest::intermediate_state::IntermediateState;
use crate::stream::combined_state::CombinedState;
use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt::Debug;
use core::pin::Pin;
use fluxion_core::fluxion::Fluxion;
use fluxion_core::fluxion_mutex::FluxionMutex;
use fluxion_core::into_stream::IntoStream;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_send_stream::MaybeSendStream;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use fluxion_core::timestamped::Timestamped;
use futures::future::ready;
use futures::{Stream, StreamExt};

type PinnedStreams<T> = Vec<Pin<Box<dyn MaybeSendStream<Item = StreamItem<T>> + 'static>>>;

pub trait CombineLatestExt<T>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Clone + Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    fn combine_latest<IS>(
        self,
        others: Vec<IS>,
        filter: impl Fn(&CombinedState<T::Inner, T::Timestamp>) -> bool
            + MaybeSend
            + MaybeSync
            + 'static,
    ) -> impl Stream<Item = StreamItem<CombinedState<T::Inner, T::Timestamp>>>
           + Unpin
           + MaybeSend
           + MaybeSync
    where
        IS: IntoStream<Item = StreamItem<T>>,
        IS::Stream: Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync + 'static,
        CombinedState<T::Inner, T::Timestamp>: Timestamped<Inner = CombinedState<T::Inner, T::Timestamp>, Timestamp = T::Timestamp>
            + MaybeSend
            + MaybeSync
            + 'static;
}

impl<T, S> CombineLatestExt<T> for S
where
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Clone + Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
    S: Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync + 'static,
    CombinedState<T::Inner, T::Timestamp>: Timestamped<Inner = CombinedState<T::Inner, T::Timestamp>, Timestamp = T::Timestamp>
        + MaybeSend
        + MaybeSync
        + 'static,
{
    fn combine_latest<IS>(
        self,
        others: Vec<IS>,
        filter: impl Fn(&CombinedState<T::Inner, T::Timestamp>) -> bool
            + MaybeSend
            + MaybeSync
            + 'static,
    ) -> impl Stream<Item = StreamItem<CombinedState<T::Inner, T::Timestamp>>>
           + Unpin
           + MaybeSend
           + MaybeSync
    where
        IS: IntoStream<Item = StreamItem<T>>,
        IS::Stream: Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync + 'static,
        CombinedState<T::Inner, T::Timestamp>:
            Timestamped<Inner = CombinedState<T::Inner, T::Timestamp>, Timestamp = T::Timestamp>,
    {
        use StreamItem;
        let mut streams: PinnedStreams<T> = vec![];

        streams.push(Box::pin(self));
        for into_stream in others {
            let stream = into_stream.into_stream();
            streams.push(Box::pin(stream));
        }

        let num_streams = streams.len();
        let state = Arc::new(FluxionMutex::new(IntermediateState::new(num_streams)));

        let combined_stream = IndexedOrderedMerge::new(streams)
            .filter_map({
                let state = Arc::clone(&state);

                move |(item, index)| {
                    let state = Arc::clone(&state);
                    async move {
                        match item {
                            StreamItem::Value(value) => {
                                let mut guard = state.lock();
                                guard.insert(index, value);

                                if guard.is_complete() {
                                    Some(StreamItem::Value(guard.clone()))
                                } else {
                                    None
                                }
                            }
                            StreamItem::Error(e) => Some(StreamItem::Error(e)),
                        }
                    }
                }
            })
            .map(|item| {
                item.map(|state| {
                    let value_timestamp_pairs: Vec<(T::Inner, T::Timestamp)> = state
                        .get_ordered_values()
                        .iter()
                        .map(|ordered_val| {
                            (ordered_val.clone().into_inner(), ordered_val.timestamp())
                        })
                        .collect();
                    let timestamp = state.last_timestamp().expect("State must have timestamp");
                    CombinedState::new(value_timestamp_pairs, timestamp)
                })
            })
            .filter(move |item| match item {
                StreamItem::Value(combined_state) => ready(filter(combined_state)),
                StreamItem::Error(_) => ready(true),
            });

        Box::pin(combined_stream)
    }
}

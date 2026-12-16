// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::ordered_merge::indexed_ordered_merge::IndexedOrderedMerge;
use crate::stream::take_while_with::take_while_item::TakeWhileItem;
use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt::Debug;
use core::pin::Pin;
use fluxion_core::fluxion::Fluxion;
use fluxion_core::fluxion_mutex::FluxionMutex;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_send_stream::MaybeSendStream;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use futures::stream::StreamExt;
use futures::Stream;

type PinnedStream<T> = Pin<Box<dyn MaybeSendStream<Item = StreamItem<T>> + 'static>>;

pub trait TakeWhileExt<TItem, TFilter, S>: Stream<Item = StreamItem<TItem>> + Sized
where
    TItem: Fluxion,
    TItem::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    TItem::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
    TFilter: Fluxion<Timestamp = TItem::Timestamp>,
    TFilter::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    S: Stream<Item = StreamItem<TFilter>> + MaybeSend + MaybeSync + 'static,
{
    fn take_while_with(
        self,
        filter_stream: S,
        filter: impl Fn(&TFilter::Inner) -> bool + MaybeSend + MaybeSync + 'static,
    ) -> impl Stream<Item = StreamItem<TItem>>;
}

impl<TItem, TFilter, S, P> TakeWhileExt<TItem, TFilter, S> for P
where
    P: Stream<Item = StreamItem<TItem>> + Unpin + MaybeSend + MaybeSync + 'static,
    TItem: Fluxion,
    TItem::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    TItem::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
    TFilter: Fluxion<Timestamp = TItem::Timestamp>,
    TFilter::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    S: Stream<Item = StreamItem<TFilter>> + MaybeSend + MaybeSync + 'static,
{
    fn take_while_with(
        self,
        filter_stream: S,
        filter: impl Fn(&TFilter::Inner) -> bool + MaybeSend + MaybeSync + 'static,
    ) -> impl Stream<Item = StreamItem<TItem>> {
        let filter = Arc::new(filter);

        let source_stream =
            self.map(|item| item.map(|value| TakeWhileItem::<TItem, TFilter>::Source(value)));

        let filter_stream = filter_stream
            .map(|item| item.map(|value| TakeWhileItem::<TItem, TFilter>::Filter(value)));

        let streams: Vec<PinnedStream<TakeWhileItem<TItem, TFilter>>> =
            vec![Box::pin(source_stream), Box::pin(filter_stream)];

        let state = Arc::new(FluxionMutex::new((None::<TFilter::Inner>, false)));

        let combined_stream = IndexedOrderedMerge::new(streams).filter_map({
            let state = Arc::clone(&state);
            move |(stream_item, _index)| {
                let state = Arc::clone(&state);
                let filter = Arc::clone(&filter);

                async move {
                    match stream_item {
                        StreamItem::Error(e) => Some(StreamItem::Error(e)),
                        StreamItem::Value(item) => {
                            let mut guard = state.lock();
                            let (filter_state, terminated) = &mut *guard;

                            if *terminated {
                                return None;
                            }

                            match item {
                                TakeWhileItem::Filter(filter_val) => {
                                    *filter_state = Some(filter_val.clone().into_inner());
                                    None
                                }
                                TakeWhileItem::Source(source_val) => {
                                    filter_state.as_ref().map_or_else(
                                        || None,
                                        |fval| {
                                            if filter(fval) {
                                                Some(StreamItem::Value(source_val.clone()))
                                            } else {
                                                *terminated = true;
                                                None
                                            }
                                        },
                                    )
                                }
                            }
                        }
                    }
                }
            }
        });

        Box::pin(combined_stream)
    }
}

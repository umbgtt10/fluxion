// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::ordered_merge::indexed_ordered_merge::IndexedOrderedMerge;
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
use futures::{Stream, StreamExt};

pub trait TakeLatestWhenExt<T>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    fn take_latest_when<IS>(
        self,
        filter_stream: IS,
        filter: impl Fn(&T::Inner) -> bool + MaybeSend + MaybeSync + 'static,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync
    where
        IS: IntoStream<Item = StreamItem<T>>,
        IS::Stream: MaybeSend + MaybeSync + 'static;
}

impl<T, S> TakeLatestWhenExt<T> for S
where
    S: Stream<Item = StreamItem<T>> + Unpin + MaybeSend + MaybeSync + 'static,
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    fn take_latest_when<IS>(
        self,
        filter_stream: IS,
        filter: impl Fn(&T::Inner) -> bool + MaybeSend + MaybeSync + 'static,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync
    where
        IS: IntoStream<Item = StreamItem<T>>,
        IS::Stream: MaybeSend + MaybeSync + 'static,
    {
        let streams: Vec<Pin<Box<dyn MaybeSendStream<Item = StreamItem<T>>>>> =
            vec![Box::pin(self), Box::pin(filter_stream.into_stream())];

        let source_value = Arc::new(FluxionMutex::new(None));
        let filter = Arc::new(filter);

        let combined_stream = IndexedOrderedMerge::new(streams).filter_map(move |(item, index)| {
            let source_value = Arc::clone(&source_value);
            let filter = Arc::clone(&filter);
            async move {
                match item {
                    StreamItem::Value(ordered_value) => match index {
                        0 => {
                            let mut source = source_value.lock();
                            *source = Some(ordered_value);
                            None
                        }
                        1 => {
                            let source = source_value.lock();

                            let filter_inner = ordered_value.clone().into_inner();

                            if filter(&filter_inner) {
                                source.as_ref().map(|src| {
                                    StreamItem::Value(T::with_timestamp(
                                        src.clone().into_inner(),
                                        ordered_value.timestamp(),
                                    ))
                                })
                            } else {
                                None
                            }
                        }
                        _ => None,
                    },
                    StreamItem::Error(e) => Some(StreamItem::Error(e)),
                }
            }
        });

        Box::pin(combined_stream)
    }
}

// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::ordered_merge::indexed_ordered_merge::IndexedOrderedMerge;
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
use futures::{Stream, StreamExt};

type SharedState<V, TS> = Arc<FluxionMutex<Option<(V, TS)>>>;

pub trait EmitWhenExt<T>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    fn emit_when<IS>(
        self,
        filter_stream: IS,
        filter: impl Fn(&CombinedState<T::Inner, T::Timestamp>) -> bool
            + MaybeSend
            + MaybeSync
            + 'static,
    ) -> impl Stream<Item = StreamItem<T>>
    where
        IS: IntoStream<Item = StreamItem<T>>,
        IS::Stream: MaybeSend + MaybeSync + 'static;
}

impl<T, S> EmitWhenExt<T> for S
where
    S: Stream<Item = StreamItem<T>> + Unpin + MaybeSend + MaybeSync + 'static,
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    fn emit_when<IS>(
        self,
        filter_stream: IS,
        filter: impl Fn(&CombinedState<T::Inner, T::Timestamp>) -> bool
            + MaybeSend
            + MaybeSync
            + 'static,
    ) -> impl Stream<Item = StreamItem<T>>
    where
        IS: IntoStream<Item = StreamItem<T>>,
        IS::Stream: MaybeSend + MaybeSync + 'static,
    {
        let streams: Vec<Pin<Box<dyn MaybeSendStream<Item = StreamItem<T>>>>> =
            vec![Box::pin(self), Box::pin(filter_stream.into_stream())];

        let source_value: SharedState<T::Inner, T::Timestamp> = Arc::new(FluxionMutex::new(None));
        let filter_value: SharedState<T::Inner, T::Timestamp> = Arc::new(FluxionMutex::new(None));
        let filter = Arc::new(filter);

        let combined_stream = IndexedOrderedMerge::new(streams).filter_map(move |(item, index)| {
            let source_value = Arc::clone(&source_value);
            let filter_value = Arc::clone(&filter_value);
            let filter = Arc::clone(&filter);
            async move {
                match item {
                    StreamItem::Value(ordered_value) => match index {
                        0 => {
                            let mut source = source_value.lock();
                            let filter_val = filter_value.lock();

                            let timestamp = ordered_value.timestamp();
                            *source = Some((ordered_value.clone().into_inner(), timestamp));

                            if let Some((src, src_ts)) = source.as_ref() {
                                if let Some((filt, filt_ts)) = filter_val.as_ref() {
                                    let combined_state = CombinedState::new(
                                        vec![(src.clone(), *src_ts), (filt.clone(), *filt_ts)],
                                        timestamp,
                                    );
                                    if filter(&combined_state) {
                                        Some(StreamItem::Value(T::with_timestamp(
                                            src.clone(),
                                            *src_ts,
                                        )))
                                    } else {
                                        None
                                    }
                                } else {
                                    None
                                }
                            } else {
                                None
                            }
                        }
                        1 => {
                            let mut filter_val = filter_value.lock();
                            let source = source_value.lock();

                            let timestamp = ordered_value.timestamp();
                            *filter_val = Some((ordered_value.clone().into_inner(), timestamp));

                            if let Some((src, src_ts)) = source.as_ref() {
                                if let Some((filt, filt_ts)) = filter_val.as_ref() {
                                    let combined_state = CombinedState::new(
                                        vec![(src.clone(), *src_ts), (filt.clone(), *filt_ts)],
                                        timestamp,
                                    );
                                    if filter(&combined_state) {
                                        Some(StreamItem::Value(T::with_timestamp(
                                            src.clone(),
                                            *filt_ts,
                                        )))
                                    } else {
                                        None
                                    }
                                } else {
                                    None
                                }
                            } else {
                                None
                            }
                        }
                        _ => {
                            warn!("emit_when: unexpected stream index {} — ignoring", index);
                            None
                        }
                    },
                    StreamItem::Error(e) => Some(StreamItem::Error(e)),
                }
            }
        });

        Box::pin(combined_stream)
    }
}

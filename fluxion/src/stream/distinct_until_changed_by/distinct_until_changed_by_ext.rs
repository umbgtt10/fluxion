// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use alloc::boxed::Box;
use alloc::sync::Arc;
use core::fmt::Debug;
use fluxion_core::fluxion::Fluxion;
use fluxion_core::fluxion_mutex::FluxionMutex;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use futures::stream::StreamExt;
use futures::Stream;

pub trait DistinctUntilChangedByExt<T>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    fn distinct_until_changed_by<F>(
        self,
        compare: F,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync
    where
        F: Fn(&T::Inner, &T::Inner) -> bool + MaybeSend + MaybeSync + 'static;
}

impl<T, S> DistinctUntilChangedByExt<T> for S
where
    S: Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync + 'static,
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    fn distinct_until_changed_by<F>(
        self,
        compare: F,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync
    where
        F: Fn(&T::Inner, &T::Inner) -> bool + MaybeSend + MaybeSync + 'static,
    {
        let last_value: Arc<FluxionMutex<Option<T::Inner>>> = Arc::new(FluxionMutex::new(None));
        let compare = Arc::new(compare);

        let stream = self.filter_map(move |item| {
            let last_value = Arc::clone(&last_value);
            let compare = Arc::clone(&compare);

            async move {
                match item {
                    StreamItem::Value(value) => {
                        let current_inner = value.clone().into_inner();

                        let mut last = last_value.lock();

                        let should_emit = match last.as_ref() {
                            None => true,
                            Some(prev) => !compare(&current_inner, prev),
                        };

                        if should_emit {
                            *last = Some(current_inner);

                            Some(StreamItem::Value(value))
                        } else {
                            None
                        }
                    }
                    StreamItem::Error(e) => Some(StreamItem::Error(e)),
                }
            }
        });

        Box::pin(stream)
    }
}

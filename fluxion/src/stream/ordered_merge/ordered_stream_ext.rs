// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::ordered_merge::indexed_ordered_merge::IndexedOrderedMerge;
use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt::Debug;
use core::pin::Pin;
use fluxion_core::fluxion::Fluxion;
use fluxion_core::into_stream::IntoStream;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_send_stream::MaybeSendStream;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use futures::{Stream, StreamExt};

type PinnedStreams<T> = Vec<Pin<Box<dyn MaybeSendStream<Item = StreamItem<T>> + 'static>>>;

pub trait OrderedStreamExt<T>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion + Unpin,
    T::Inner: Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    fn ordered_merge<IS>(
        self,
        others: Vec<IS>,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync
    where
        IS: IntoStream<Item = StreamItem<T>>,
        IS::Stream: Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync + 'static;
}

impl<T, S> OrderedStreamExt<T> for S
where
    T: Fluxion + Unpin,
    T::Inner: Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
    S: Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync + 'static,
{
    fn ordered_merge<IS>(
        self,
        others: Vec<IS>,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync
    where
        IS: IntoStream<Item = StreamItem<T>>,
        IS::Stream: Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync + 'static,
    {
        let mut all_streams: PinnedStreams<T> = vec![];
        all_streams.push(Box::pin(self));
        for into_stream in others {
            let stream = into_stream.into_stream();
            all_streams.push(Box::pin(stream));
        }

        StreamExt::map(IndexedOrderedMerge::new(all_streams), |(item, _index)| item)
    }
}

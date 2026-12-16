// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

macro_rules! define_ordered_merge_impl {
    ($($bounds:tt)*) => {
        use crate::ordered_merge::indexed_ordered_merge::IndexedOrderedMerge;
        use alloc::boxed::Box;
        use alloc::vec;
        use alloc::vec::Vec;
        use core::fmt::Debug;
        use core::pin::Pin;
        use fluxion_core::{into_stream::IntoStream, Fluxion, StreamItem};
        use futures::{Stream, StreamExt};

        type PinnedStreams<T> = Vec<Pin<Box<dyn Stream<Item = StreamItem<T>> + $($bounds)* 'static>>>;

        pub trait OrderedStreamExt<T>: Stream<Item = StreamItem<T>> + Sized
        where
            T: Fluxion + Unpin,
            T::Inner: Debug + Ord + Unpin + $($bounds)* 'static,
            T::Timestamp: Debug + Ord + Copy + $($bounds)* 'static,
        {
            fn ordered_merge<IS>(self, others: Vec<IS>) -> impl Stream<Item = StreamItem<T>> + $($bounds)*
            where
                IS: IntoStream<Item = StreamItem<T>>,
                IS::Stream: Stream<Item = StreamItem<T>> + $($bounds)* 'static;
        }

        impl<T, S> OrderedStreamExt<T> for S
        where
            T: Fluxion + Unpin,
            T::Inner: Debug + Ord + Unpin + $($bounds)* 'static,
            T::Timestamp: Debug + Ord + Copy + $($bounds)* 'static,
            S: Stream<Item = StreamItem<T>> + $($bounds)* 'static,
        {
            fn ordered_merge<IS>(self, others: Vec<IS>) -> impl Stream<Item = StreamItem<T>> + $($bounds)*
            where
                IS: IntoStream<Item = StreamItem<T>>,
                IS::Stream: Stream<Item = StreamItem<T>> + $($bounds)* 'static,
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

        pub fn ordered_merge_with_index<T>(
            streams: PinnedStreams<T>,
        ) -> impl Stream<Item = (StreamItem<T>, usize)> + $($bounds)*
        where
            T: Fluxion + Unpin,
            T::Inner: Debug + Ord + Unpin + $($bounds)* 'static,
            T::Timestamp: Debug + Ord + Copy + $($bounds)* 'static,
        {
            IndexedOrderedMerge::new(streams)
        }
    };
}

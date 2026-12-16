// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::ordered_merge::indexed_ordered_merge::IndexedOrderedMerge;
use alloc::boxed::Box;
use alloc::vec::Vec;
use core::pin::Pin;
use core::task::{Context, Poll};
use futures::{Stream, StreamExt};

type SendStream<T> = Pin<Box<dyn Stream<Item = T> + Send + Sync>>;

pub struct OrderedMerge<T> {
    merge: IndexedOrderedMerge<SendStream<T>>,
}

impl<T> OrderedMerge<T>
where
    T: Send + Ord + 'static,
{
    #[must_use]
    pub fn new<S>(streams: Vec<S>) -> Self
    where
        S: Stream<Item = T> + Send + Sync + 'static,
    {
        let streams = streams
            .into_iter()
            .map(|stream| Box::pin(stream) as SendStream<T>)
            .collect();

        Self {
            merge: IndexedOrderedMerge::new(streams),
        }
    }
}

impl<T> Stream for OrderedMerge<T>
where
    T: Send + Unpin + Ord + 'static,
{
    type Item = T;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        self.merge
            .poll_next_unpin(cx)
            .map(|next| next.map(|(item, _index)| item))
    }
}

pub trait OrderedMergeExt {
    type Item;

    fn ordered_merge(self) -> OrderedMerge<Self::Item>;
}

impl<T, S> OrderedMergeExt for Vec<S>
where
    S: Stream<Item = T> + Send + Sync + 'static,
    T: Send + Ord + 'static,
{
    type Item = T;

    fn ordered_merge(self) -> OrderedMerge<Self::Item> {
        OrderedMerge::new(self)
    }
}

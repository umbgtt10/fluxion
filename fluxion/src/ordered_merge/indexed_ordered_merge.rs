// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use alloc::vec::Vec;
use core::pin::Pin;
use core::task::{Context, Poll};
use futures::Stream;

/// Merges streams by their items' order, one item buffered per stream: each
/// poll yields the smallest item buffered, with the index of the stream it
/// came from, without waiting for a stream that is pending. Equal items come
/// from the lower index first.
pub struct IndexedOrderedMerge<S: Stream> {
    streams: Vec<S>,
    buffered: Vec<Option<S::Item>>,
}

impl<S: Stream> IndexedOrderedMerge<S> {
    #[must_use]
    pub fn new(streams: Vec<S>) -> Self {
        let buffered = streams.iter().map(|_| None).collect();
        Self { streams, buffered }
    }
}

impl<S> Stream for IndexedOrderedMerge<S>
where
    S: Stream + Unpin,
    S::Item: Ord + Unpin,
{
    type Item = (S::Item, usize);

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = Pin::into_inner(self);
        let mut any_pending = false;

        for (stream, slot) in this.streams.iter_mut().zip(this.buffered.iter_mut()) {
            if slot.is_none() {
                match Pin::new(stream).poll_next(cx) {
                    Poll::Ready(Some(item)) => *slot = Some(item),
                    Poll::Ready(None) => {}
                    Poll::Pending => any_pending = true,
                }
            }
        }

        let smallest = this
            .buffered
            .iter()
            .enumerate()
            .filter_map(|(index, slot)| slot.as_ref().map(|item| (index, item)))
            .min_by(|(_, left), (_, right)| left.cmp(right))
            .map(|(index, _)| index);

        match smallest {
            Some(index) => Poll::Ready(this.buffered[index].take().map(|item| (item, index))),
            None if any_pending => Poll::Pending,
            None => Poll::Ready(None),
        }
    }
}

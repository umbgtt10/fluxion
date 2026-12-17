// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use alloc::vec::Vec;
use core::pin::Pin;
use core::task::{Context, Poll};
use futures::stream::Fuse;
use futures::{Stream, StreamExt};

/// Merges streams by their items' `Ord`, yielding each item with the index of its stream.
///
/// It holds at most one item per stream. Each poll fills the empty slot of every stream that is
/// ready, then yields the smallest item held as `(item, index)`; equal items leave from the lower
/// index first. It never waits for a stream that is pending: the items held leave even if a
/// pending stream could later produce a smaller one. Order therefore holds among the items ready
/// together, not globally: an item that arrives after a larger one has left comes out after it.
/// A stream's own items keep their order. It returns `Pending` only when it holds nothing and a
/// stream is pending, and ends when every stream has ended and nothing is held (ADR-0001). The
/// stream operators that merge streams are built on it.
///
/// A stream that has ended is not polled again, so an input that must not be polled after its
/// end, as `futures::stream::unfold`, needs no `.fuse()`.
///
/// # Errors
///
/// It handles no errors: items are compared as they are. A `StreamItem` orders an error before
/// every value, so an error held beside values leaves first.
///
/// # Timestamps
///
/// It assigns none: each item leaves unchanged.
///
/// # Runtimes
///
/// Every runtime.
///
/// # Example
///
/// ```
/// use fluxion_rx::ordered_merge::indexed_ordered_merge::IndexedOrderedMerge;
/// use futures::channel::mpsc::unbounded;
/// use futures::StreamExt;
///
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() -> anyhow::Result<()> {
/// let (first_tx, first) = unbounded::<i32>();
/// let (second_tx, second) = unbounded::<i32>();
/// let mut merged = IndexedOrderedMerge::new(vec![first, second]);
///
/// first_tx.unbounded_send(3)?;
/// second_tx.unbounded_send(2)?;
/// second_tx.unbounded_send(3)?;
/// assert_eq!(merged.next().await, Some((2, 1)));
/// assert_eq!(merged.next().await, Some((3, 0)));
/// assert_eq!(merged.next().await, Some((3, 1)));
///
/// first_tx.unbounded_send(5)?;
/// assert_eq!(merged.next().await, Some((5, 0)));
/// second_tx.unbounded_send(1)?;
/// assert_eq!(merged.next().await, Some((1, 1)));
///
/// drop(first_tx);
/// drop(second_tx);
/// assert_eq!(merged.next().await, None);
/// # Ok(())
/// # }
/// ```
pub struct IndexedOrderedMerge<S: Stream> {
    streams: Vec<Fuse<S>>,
    buffered: Vec<Option<S::Item>>,
}

impl<S: Stream> IndexedOrderedMerge<S> {
    /// Creates the merge of `streams`; an item's index is its stream's position in the vector.
    #[must_use]
    pub fn new(streams: Vec<S>) -> Self {
        let buffered = streams.iter().map(|_| None).collect();
        let streams = streams.into_iter().map(StreamExt::fuse).collect();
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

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

/// Merges streams of one item type by their `Ord`: one item held per stream, the smallest ready
/// one first.
///
/// It is [`IndexedOrderedMerge`] without the index. It holds at most one item per stream; each
/// poll fills the empty slot of every stream that is ready and yields the smallest item held;
/// equal items leave from the earlier stream in the vector first. It never waits for a stream
/// that is pending, so order holds among the items ready together, not globally: an item that
/// arrives after a larger one has left comes out after it. It ends when every stream has ended
/// and nothing is held. It boxes each stream, and asks `Send + Sync` of them on every runtime.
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
/// use fluxion_rx::ordered_merge::ordered_merge::OrderedMerge;
/// use futures::channel::mpsc::unbounded;
/// use futures::StreamExt;
///
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() -> anyhow::Result<()> {
/// let (fast_tx, fast) = unbounded::<u64>();
/// let (slow_tx, slow) = unbounded::<u64>();
/// let mut merged = OrderedMerge::new(vec![fast, slow]);
///
/// fast_tx.unbounded_send(20)?;
/// slow_tx.unbounded_send(10)?;
/// assert_eq!(merged.next().await, Some(10));
/// assert_eq!(merged.next().await, Some(20));
///
/// fast_tx.unbounded_send(40)?;
/// assert_eq!(merged.next().await, Some(40));
/// slow_tx.unbounded_send(30)?;
/// assert_eq!(merged.next().await, Some(30));
/// # Ok(())
/// # }
/// ```
pub struct OrderedMerge<T> {
    merge: IndexedOrderedMerge<SendStream<T>>,
}

impl<T> OrderedMerge<T>
where
    T: Send + Ord + 'static,
{
    /// Creates the merge of `streams`; equal items leave from the earlier stream first.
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

/// Builds an [`OrderedMerge`] from a vector of streams.
pub trait OrderedMergeExt {
    /// The item type of the streams, and of the merge.
    type Item;

    /// Returns the [`OrderedMerge`] of the streams in the vector.
    ///
    /// The same as [`OrderedMerge::new`]: one item held per stream, the smallest ready one first,
    /// equal items from the earlier stream first, never waiting for a stream that is pending. It
    /// ends when every stream has ended and nothing is held.
    ///
    /// # Errors
    ///
    /// It handles no errors: a `StreamItem` error is ordered before every value.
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
    /// use fluxion_rx::ordered_merge::ordered_merge::OrderedMergeExt;
    /// use futures::stream::iter;
    /// use futures::StreamExt;
    ///
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() {
    /// let merged = vec![iter(vec![1, 4, 5]), iter(vec![2, 3, 6])].ordered_merge();
    ///
    /// assert_eq!(merged.collect::<Vec<i32>>().await, vec![1, 2, 3, 4, 5, 6]);
    /// # }
    /// ```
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

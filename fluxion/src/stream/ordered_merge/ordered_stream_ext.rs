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

/// The `ordered_merge` operator.
pub trait OrderedStreamExt<T>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion + Unpin,
    T::Inner: Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    /// Emits every item of this stream and of `others`, merged by timestamp.
    ///
    /// The streams are merged by [`IndexedOrderedMerge`]. It holds at most one item per stream;
    /// each poll takes an item from every stream that is ready and has none held, then emits the
    /// held item with the smallest timestamp; equal timestamps leave from the earlier stream
    /// first (`self`, then `others` in their order). It never waits for a stream that is
    /// pending, so order holds among the items ready together, not globally: an item that
    /// arrives after a later-stamped one has left comes out after it. A stream's own items keep
    /// their order. Every item is emitted once; nothing is dropped or combined. The stream ends
    /// when every input has ended.
    ///
    /// # Errors
    ///
    /// An error is passed on and the merge goes on. An error held beside values leaves before
    /// them.
    ///
    /// # Timestamps
    ///
    /// Each item keeps its own timestamp.
    ///
    /// # Runtimes
    ///
    /// Every runtime.
    ///
    /// # Example
    ///
    /// ```
    /// use fluxion_core::stream_item::StreamItem;
    /// use fluxion_rx::stream::ordered_merge::ordered_stream_ext::OrderedStreamExt;
    /// use fluxion_test_utils::helpers::test_channel;
    /// use fluxion_test_utils::sequenced::Sequenced;
    /// use futures::StreamExt;
    ///
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() -> anyhow::Result<()> {
    /// let (first_tx, first) = test_channel::<Sequenced<&str>>();
    /// let (second_tx, second) = test_channel::<Sequenced<&str>>();
    /// let mut merged = first.ordered_merge(vec![second]);
    ///
    /// first_tx.unbounded_send(Sequenced::with_timestamp("b", 2))?;
    /// second_tx.unbounded_send(Sequenced::with_timestamp("a", 1))?;
    /// let expected = Sequenced::with_timestamp("a", 1);
    /// assert_eq!(merged.next().await, Some(StreamItem::Value(expected)));
    /// let expected = Sequenced::with_timestamp("b", 2);
    /// assert_eq!(merged.next().await, Some(StreamItem::Value(expected)));
    ///
    /// first_tx.unbounded_send(Sequenced::with_timestamp("d", 4))?;
    /// let expected = Sequenced::with_timestamp("d", 4);
    /// assert_eq!(merged.next().await, Some(StreamItem::Value(expected)));
    /// second_tx.unbounded_send(Sequenced::with_timestamp("c", 3))?;
    /// let expected = Sequenced::with_timestamp("c", 3);
    /// assert_eq!(merged.next().await, Some(StreamItem::Value(expected)));
    /// # Ok(())
    /// # }
    /// ```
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

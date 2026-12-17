// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use alloc::vec::Vec;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use futures::{Stream, StreamExt, stream::iter};

/// The `start_with` operator.
pub trait StartWithExt<T>: Stream<Item = StreamItem<T>> + Sized {
    /// Emits `initial_values`, then every item of this stream.
    ///
    /// The initial items are emitted first, in the vector's order, without waiting for the
    /// source; then the source's items follow as they arrive. Nothing is compared or reordered:
    /// an initial item leaves first whatever its timestamp, as this is no ordered merge. The
    /// stream ends when the source ends.
    ///
    /// # Errors
    ///
    /// An error among the initial items or from the source is passed on, and the stream goes on.
    ///
    /// # Timestamps
    ///
    /// Every item keeps its own: an initial item carries the timestamp it was built with.
    ///
    /// # Runtimes
    ///
    /// Every runtime.
    ///
    /// # Example
    ///
    /// ```
    /// use fluxion_core::stream_item::StreamItem;
    /// use fluxion_rx::stream::start_with::start_with_ext::StartWithExt;
    /// use fluxion_test_utils::helpers::test_channel;
    /// use fluxion_test_utils::sequenced::Sequenced;
    /// use futures::StreamExt;
    ///
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() -> anyhow::Result<()> {
    /// let (tx, source) = test_channel::<Sequenced<i32>>();
    /// let initial = vec![StreamItem::Value(Sequenced::with_timestamp(0, 9))];
    /// let mut stream = source.start_with(initial);
    ///
    /// tx.unbounded_send(Sequenced::with_timestamp(1, 1))?;
    /// let expected = Sequenced::with_timestamp(0, 9);
    /// assert_eq!(stream.next().await, Some(StreamItem::Value(expected)));
    /// let expected = Sequenced::with_timestamp(1, 1);
    /// assert_eq!(stream.next().await, Some(StreamItem::Value(expected)));
    ///
    /// drop(tx);
    /// assert_eq!(stream.next().await, None);
    /// # Ok(())
    /// # }
    /// ```
    fn start_with(
        self,
        initial_values: Vec<StreamItem<T>>,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync;
}

impl<S, T> StartWithExt<T> for S
where
    S: Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync,
    T: MaybeSend + MaybeSync,
{
    fn start_with(
        self,
        initial_values: Vec<StreamItem<T>>,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync {
        let initial_stream = iter(initial_values);
        initial_stream.chain(self)
    }
}

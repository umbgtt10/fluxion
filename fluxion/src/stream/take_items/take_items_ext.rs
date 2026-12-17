// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use futures::{Stream, StreamExt};

/// The [`take_items`](TakeItemsExt::take_items) operator, on every stream of [`StreamItem`]s.
pub trait TakeItemsExt<T>: Stream<Item = StreamItem<T>> + Sized {
    /// Emits the first `n` items of the stream, errors included, then ends.
    ///
    /// Every item counts towards `n`, an `Error` item as much as a value. After the `n`-th item
    /// the stream ends without polling the source again, even if the source is still open;
    /// `take_items(0)` ends at once. If the source ends first, the stream ends with it. Nothing
    /// is buffered or reordered.
    ///
    /// # Errors
    ///
    /// An `Error` item is passed on and counts as one of the `n` items. To count values only,
    /// consume the errors first with
    /// [`on_error`](crate::stream::on_error::on_error_ext::OnErrorExt::on_error).
    ///
    /// # Timestamps
    ///
    /// Items are passed on as they came; `T` need not be timestamped.
    ///
    /// # Runtimes
    ///
    /// Every runtime.
    ///
    /// # Example
    ///
    /// ```
    /// use fluxion_core::fluxion_error::FluxionError;
    /// use fluxion_core::stream_item::StreamItem;
    /// use fluxion_rx::stream::take_items::take_items_ext::TakeItemsExt;
    /// use fluxion_test_utils::helpers::test_channel_with_errors;
    /// use fluxion_test_utils::sequenced::Sequenced;
    /// use futures::StreamExt;
    ///
    /// # use anyhow::Result;
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() -> Result<()> {
    /// let (tx, source) = test_channel_with_errors::<Sequenced<i32>>();
    /// let first_three = source.take_items(3);
    ///
    /// tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 1)))?;
    /// tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("retry")))?;
    /// tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(2, 3)))?;
    /// tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(3, 4)))?;
    ///
    /// // `tx` is still open: the stream ends after its third item.
    /// let items: Vec<_> = first_three.collect().await;
    /// assert_eq!(items.len(), 3);
    /// assert_eq!(items[0], StreamItem::Value(Sequenced::with_timestamp(1, 1)));
    /// assert!(items[1].is_error());
    /// assert_eq!(items[2], StreamItem::Value(Sequenced::with_timestamp(2, 3)));
    /// # Ok(())
    /// # }
    /// ```
    fn take_items(self, n: usize) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync;
}

impl<S, T> TakeItemsExt<T> for S
where
    S: Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync,
{
    fn take_items(self, n: usize) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync {
        StreamExt::take(self, n)
    }
}

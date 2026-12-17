// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use futures::{Stream, StreamExt};

/// The [`skip_items`](SkipItemsExt::skip_items) operator, on every stream of [`StreamItem`]s.
pub trait SkipItemsExt<T>: Stream<Item = StreamItem<T>> + Sized {
    /// Drops the first `n` items of the stream, errors included, then emits every item after them.
    ///
    /// Every item counts towards `n`, an `Error` item as much as a value: an error among the first
    /// `n` items is dropped and never reaches the consumer. After them, every item is passed on as
    /// it came, and the stream ends when the source ends. Nothing is buffered or reordered.
    ///
    /// # Errors
    ///
    /// An `Error` item counts as one of the `n` items, and is dropped if it is among them. After
    /// them, an error is passed on and the stream continues.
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
    /// use fluxion_rx::stream::skip_items::skip_items_ext::SkipItemsExt;
    /// use fluxion_test_utils::helpers::test_channel_with_errors;
    /// use fluxion_test_utils::sequenced::Sequenced;
    /// use futures::StreamExt;
    ///
    /// # use anyhow::Result;
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() -> Result<()> {
    /// let (tx, source) = test_channel_with_errors::<Sequenced<i32>>();
    /// let after_two = source.skip_items(2);
    ///
    /// tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("warm-up")))?;
    /// tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 2)))?;
    /// tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(2, 3)))?;
    /// tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(3, 4)))?;
    /// drop(tx);
    ///
    /// let items: Vec<_> = after_two.collect().await;
    /// assert_eq!(
    ///     items,
    ///     vec![
    ///         StreamItem::Value(Sequenced::with_timestamp(2, 3)),
    ///         StreamItem::Value(Sequenced::with_timestamp(3, 4)),
    ///     ]
    /// );
    /// # Ok(())
    /// # }
    /// ```
    fn skip_items(self, n: usize) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync;
}

impl<S, T> SkipItemsExt<T> for S
where
    S: Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync,
{
    fn skip_items(self, n: usize) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync {
        StreamExt::skip(self, n)
    }
}

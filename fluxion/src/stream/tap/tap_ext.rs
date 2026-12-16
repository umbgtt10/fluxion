// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use core::fmt::Debug;
use fluxion_core::fluxion::Fluxion;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use futures::{Stream, StreamExt};

/// The [`tap`](TapExt::tap) operator, on every stream of [`StreamItem`]s.
pub trait TapExt<T>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + 'static + MaybeSend + MaybeSync,
    T::Timestamp: Debug + Ord + Copy + 'static + MaybeSend + MaybeSync,
{
    /// Emits every item of the stream unchanged, calling `f` with each value's inner value first.
    ///
    /// `f` receives `&T::Inner`, taken from a clone of the item, when the stream is polled for
    /// that item -- not when the source produced it. `f` cannot change or drop an item. Nothing
    /// is buffered or reordered, and the stream ends when the source ends.
    ///
    /// # Errors
    ///
    /// `f` is not called for an `Error` item, which is passed on; the stream continues.
    ///
    /// # Timestamps
    ///
    /// Every item keeps its own timestamp: the items emitted are the source's.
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
    /// use fluxion_rx::stream::tap::tap_ext::TapExt;
    /// use fluxion_test_utils::helpers::test_channel_with_errors;
    /// use fluxion_test_utils::sequenced::Sequenced;
    /// use futures::StreamExt;
    /// use std::sync::atomic::{AtomicI32, Ordering};
    /// use std::sync::Arc;
    ///
    /// # use anyhow::Result;
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() -> Result<()> {
    /// let (tx, source) = test_channel_with_errors::<Sequenced<i32>>();
    /// let sum = Arc::new(AtomicI32::new(0));
    /// let seen = Arc::clone(&sum);
    /// let tapped = source.tap(move |n: &i32| {
    ///     seen.fetch_add(*n, Ordering::SeqCst);
    /// });
    ///
    /// tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 1)))?;
    /// tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("timeout")))?;
    /// tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(2, 3)))?;
    /// drop(tx);
    ///
    /// let items: Vec<_> = tapped.collect().await;
    /// assert_eq!(sum.load(Ordering::SeqCst), 3);
    /// assert_eq!(items.len(), 3);
    /// assert_eq!(items[0], StreamItem::Value(Sequenced::with_timestamp(1, 1)));
    /// assert!(items[1].is_error());
    /// assert_eq!(items[2], StreamItem::Value(Sequenced::with_timestamp(2, 3)));
    /// # Ok(())
    /// # }
    /// ```
    fn tap<F>(self, f: F) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync
    where
        Self: Unpin + 'static + MaybeSend + MaybeSync,
        F: FnMut(&T::Inner) + 'static + MaybeSend + MaybeSync;
}

impl<S, T> TapExt<T> for S
where
    S: Stream<Item = StreamItem<T>> + Unpin + 'static + MaybeSend + MaybeSync,
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + 'static + MaybeSend + MaybeSync,
    T::Timestamp: Debug + Ord + Copy + 'static + MaybeSend + MaybeSync,
{
    fn tap<F>(self, mut f: F) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync
    where
        Self: Unpin + 'static + MaybeSend + MaybeSync,
        F: FnMut(&T::Inner) + 'static + MaybeSend + MaybeSync,
    {
        self.map(move |item| {
            if let StreamItem::Value(value) = &item {
                f(&value.clone().into_inner());
            }
            item
        })
    }
}

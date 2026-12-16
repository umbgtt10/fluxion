// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use core::fmt::Debug;
use fluxion_core::fluxion::Fluxion;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use futures::future::ready;
use futures::Stream;
use futures::StreamExt;

/// The [`filter_ordered`](FilterOrderedExt::filter_ordered) operator, on every stream of
/// [`StreamItem`]s.
pub trait FilterOrderedExt<T>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    /// Emits the values for which the predicate returns `true`, and every error.
    ///
    /// The predicate receives the item's inner value (`&T::Inner`), taken from a clone of the
    /// item. A value that passes is emitted as it came; a value that fails is dropped. Nothing is
    /// buffered or reordered, and the stream ends when the source ends.
    ///
    /// # Errors
    ///
    /// An `Error` item is passed on without calling the predicate, and the stream continues.
    ///
    /// # Timestamps
    ///
    /// A value keeps its own timestamp: the item emitted is the source's item.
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
    /// use fluxion_rx::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt;
    /// use fluxion_test_utils::helpers::test_channel_with_errors;
    /// use fluxion_test_utils::sequenced::Sequenced;
    /// use futures::StreamExt;
    ///
    /// # use anyhow::Result;
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() -> Result<()> {
    /// let (tx, source) = test_channel_with_errors::<Sequenced<i32>>();
    /// let evens = source.filter_ordered(|n: &i32| n % 2 == 0);
    ///
    /// tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 1)))?;
    /// tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("sensor offline")))?;
    /// tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(2, 3)))?;
    /// drop(tx);
    ///
    /// let items: Vec<_> = evens.collect().await;
    /// assert_eq!(items.len(), 2);
    /// assert!(items[0].is_error());
    /// assert_eq!(items[1], StreamItem::Value(Sequenced::with_timestamp(2, 3)));
    /// # Ok(())
    /// # }
    /// ```
    fn filter_ordered<F>(
        self,
        predicate: F,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync
    where
        Self: Unpin + MaybeSend + MaybeSync + 'static,
        F: FnMut(&T::Inner) -> bool + MaybeSend + MaybeSync + 'static;
}

impl<S, T> FilterOrderedExt<T> for S
where
    S: Stream<Item = StreamItem<T>>,
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    fn filter_ordered<F>(
        self,
        mut predicate: F,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync
    where
        Self: Unpin + MaybeSend + MaybeSync + 'static,
        F: FnMut(&T::Inner) -> bool + MaybeSend + MaybeSync + 'static,
    {
        self.filter_map(move |item| {
            ready(match item {
                StreamItem::Value(value) if predicate(&value.clone().into_inner()) => {
                    Some(StreamItem::Value(value))
                }
                StreamItem::Value(_) => None,
                StreamItem::Error(e) => Some(StreamItem::Error(e)),
            })
        })
    }
}

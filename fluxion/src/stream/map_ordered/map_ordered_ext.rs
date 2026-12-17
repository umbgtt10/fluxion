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

/// The [`map_ordered`](MapOrderedExt::map_ordered) operator, on every stream of [`StreamItem`]s.
pub trait MapOrderedExt<T>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    /// Emits, for each value, the item the closure builds from it.
    ///
    /// The closure receives the whole timestamped item `T`, not its inner value, and returns a
    /// whole timestamped item `U`: `|x| x * 2` does not compile. It runs once per value, when the
    /// stream is polled. Each value gives exactly one item; nothing is buffered or reordered, and
    /// the stream ends when the source ends.
    ///
    /// # Errors
    ///
    /// An `Error` item is passed on without calling the closure, and the stream continues.
    ///
    /// # Timestamps
    ///
    /// Each item carries the timestamp the closure gives it; `map_ordered` sets none. To keep the
    /// source's timestamp, build the new item with it, as below: `Sequenced::new` would take a
    /// fresh one from its counter.
    ///
    /// # Runtimes
    ///
    /// Every runtime.
    ///
    /// # Example
    ///
    /// ```
    /// use fluxion_core::has_timestamp::HasTimestamp;
    /// use fluxion_core::stream_item::StreamItem;
    /// use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
    /// use fluxion_test_utils::helpers::test_channel;
    /// use fluxion_test_utils::sequenced::Sequenced;
    /// use futures::StreamExt;
    ///
    /// # use anyhow::Result;
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() -> Result<()> {
    /// let (tx, source) = test_channel::<Sequenced<i32>>();
    /// let doubled = source.map_ordered(|item: Sequenced<i32>| {
    ///     Sequenced::with_timestamp(item.value() * 2, item.timestamp())
    /// });
    ///
    /// tx.unbounded_send(Sequenced::with_timestamp(1, 10))?;
    /// tx.unbounded_send(Sequenced::with_timestamp(2, 20))?;
    /// drop(tx);
    ///
    /// let items: Vec<_> = doubled.collect().await;
    /// assert_eq!(
    ///     items,
    ///     vec![
    ///         StreamItem::Value(Sequenced::with_timestamp(2, 10)),
    ///         StreamItem::Value(Sequenced::with_timestamp(4, 20)),
    ///     ]
    /// );
    /// # Ok(())
    /// # }
    /// ```
    fn map_ordered<U, F>(self, f: F) -> impl Stream<Item = StreamItem<U>> + MaybeSend + MaybeSync
    where
        Self: Unpin + MaybeSend + MaybeSync + 'static,
        U: Fluxion,
        U::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
        U::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
        F: FnMut(T) -> U + MaybeSend + MaybeSync + 'static;
}

impl<S, T> MapOrderedExt<T> for S
where
    S: Stream<Item = StreamItem<T>>,
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    fn map_ordered<U, F>(
        self,
        mut f: F,
    ) -> impl Stream<Item = StreamItem<U>> + MaybeSend + MaybeSync
    where
        Self: Unpin + MaybeSend + MaybeSync + 'static,
        U: Fluxion,
        U::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
        U::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
        F: FnMut(T) -> U + MaybeSend + MaybeSync + 'static,
    {
        self.map(move |item| item.map(&mut f))
    }
}

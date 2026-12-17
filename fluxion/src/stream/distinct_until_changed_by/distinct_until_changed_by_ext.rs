// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use alloc::boxed::Box;
use alloc::sync::Arc;
use core::fmt::Debug;
use fluxion_core::fluxion::Fluxion;
use fluxion_core::fluxion_mutex::FluxionMutex;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use futures::Stream;
use futures::stream::StreamExt;

/// The [`distinct_until_changed_by`](DistinctUntilChangedByExt::distinct_until_changed_by)
/// operator, on every stream of [`StreamItem`]s.
pub trait DistinctUntilChangedByExt<T>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    /// Emits each value that `compare` finds different from the last one emitted, and every error.
    ///
    /// The first value is always emitted. For each later value the operator calls
    /// `compare(current, last)` with the new inner value and the last one emitted, which it holds
    /// as a clone. `true` means "the same": the value is dropped. `false` means it changed: it is
    /// emitted and becomes the one compared against. A dropped value never becomes the reference,
    /// so values that drift in small steps are emitted once they stray far enough from the last
    /// emitted one. Nothing is buffered or reordered, and the stream ends when the source ends.
    ///
    /// # Errors
    ///
    /// An `Error` item is passed on without calling `compare`, and leaves the held value as it is.
    /// The stream continues.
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
    /// use fluxion_core::stream_item::StreamItem;
    /// use fluxion_rx::stream::distinct_until_changed_by::distinct_until_changed_by_ext::DistinctUntilChangedByExt;
    /// use fluxion_test_utils::helpers::test_channel;
    /// use fluxion_test_utils::sequenced::Sequenced;
    /// use futures::StreamExt;
    ///
    /// # use anyhow::Result;
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() -> Result<()> {
    /// let (tx, source) = test_channel::<Sequenced<i32>>();
    /// let readings = source.distinct_until_changed_by(|current: &i32, last: &i32| {
    ///     (current - last).abs() < 5
    /// });
    ///
    /// for (n, timestamp) in [(10, 1), (13, 2), (16, 3), (17, 4), (30, 5)] {
    ///     tx.unbounded_send(Sequenced::with_timestamp(n, timestamp))?;
    /// }
    /// drop(tx);
    ///
    /// let items: Vec<_> = readings.collect().await;
    /// assert_eq!(
    ///     items,
    ///     vec![
    ///         StreamItem::Value(Sequenced::with_timestamp(10, 1)),
    ///         StreamItem::Value(Sequenced::with_timestamp(16, 3)),
    ///         StreamItem::Value(Sequenced::with_timestamp(30, 5)),
    ///     ]
    /// );
    /// # Ok(())
    /// # }
    /// ```
    fn distinct_until_changed_by<F>(
        self,
        compare: F,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync
    where
        F: Fn(&T::Inner, &T::Inner) -> bool + MaybeSend + MaybeSync + 'static;
}

impl<T, S> DistinctUntilChangedByExt<T> for S
where
    S: Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync + 'static,
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    fn distinct_until_changed_by<F>(
        self,
        compare: F,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync
    where
        F: Fn(&T::Inner, &T::Inner) -> bool + MaybeSend + MaybeSync + 'static,
    {
        let last_value: Arc<FluxionMutex<Option<T::Inner>>> = Arc::new(FluxionMutex::new(None));
        let compare = Arc::new(compare);

        let stream = self.filter_map(move |item| {
            let last_value = Arc::clone(&last_value);
            let compare = Arc::clone(&compare);

            async move {
                match item {
                    StreamItem::Value(value) => {
                        let current_inner = value.clone().into_inner();

                        let mut last = last_value.lock();

                        let should_emit = match last.as_ref() {
                            None => true,
                            Some(prev) => !compare(&current_inner, prev),
                        };

                        if should_emit {
                            *last = Some(current_inner);

                            Some(StreamItem::Value(value))
                        } else {
                            None
                        }
                    }
                    StreamItem::Error(e) => Some(StreamItem::Error(e)),
                }
            }
        });

        Box::pin(stream)
    }
}

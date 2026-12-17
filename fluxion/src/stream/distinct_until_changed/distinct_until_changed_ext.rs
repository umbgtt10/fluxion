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

/// The [`distinct_until_changed`](DistinctUntilChangedExt::distinct_until_changed) operator, on
/// every stream of [`StreamItem`]s.
pub trait DistinctUntilChangedExt<T>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    /// Emits each value whose inner value differs from the last one emitted, and every error.
    ///
    /// The first value is always emitted. Each later value's inner value is compared with `==`
    /// to the last one emitted, which the operator holds as a clone: equal, the value is dropped;
    /// different, it is emitted and becomes the one compared against. Only consecutive repeats
    /// are dropped: a value seen earlier is emitted again after a different one. Nothing is
    /// buffered or reordered, and the stream ends when the source ends.
    ///
    /// # Errors
    ///
    /// An `Error` item is passed on and leaves the held value as it is: a value equal to the one
    /// emitted before the error is still dropped. The stream continues.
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
    /// use fluxion_rx::stream::distinct_until_changed::distinct_until_changed_ext::DistinctUntilChangedExt;
    /// use fluxion_test_utils::helpers::test_channel_with_errors;
    /// use fluxion_test_utils::sequenced::Sequenced;
    /// use futures::StreamExt;
    ///
    /// # use anyhow::Result;
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() -> Result<()> {
    /// let (tx, source) = test_channel_with_errors::<Sequenced<bool>>();
    /// let changes = source.distinct_until_changed();
    ///
    /// tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(false, 1)))?;
    /// tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(true, 2)))?;
    /// tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("link down")))?;
    /// tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(true, 4)))?;
    /// tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(false, 5)))?;
    /// drop(tx);
    ///
    /// let items: Vec<_> = changes.collect().await;
    /// assert_eq!(items.len(), 4);
    /// assert_eq!(items[0], StreamItem::Value(Sequenced::with_timestamp(false, 1)));
    /// assert_eq!(items[1], StreamItem::Value(Sequenced::with_timestamp(true, 2)));
    /// assert!(items[2].is_error());
    /// assert_eq!(items[3], StreamItem::Value(Sequenced::with_timestamp(false, 5)));
    /// # Ok(())
    /// # }
    /// ```
    fn distinct_until_changed(self) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync;
}

impl<T, S> DistinctUntilChangedExt<T> for S
where
    S: Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync + 'static,
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    fn distinct_until_changed(self) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync {
        let last_value: Arc<FluxionMutex<Option<T::Inner>>> = Arc::new(FluxionMutex::new(None));

        let stream = self.filter_map(move |item| {
            let last_value = Arc::clone(&last_value);
            async move {
                match item {
                    StreamItem::Value(value) => {
                        let current_inner = value.clone().into_inner();

                        let mut last = last_value.lock();

                        let should_emit = match last.as_ref() {
                            None => true,
                            Some(prev) => current_inner != *prev,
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

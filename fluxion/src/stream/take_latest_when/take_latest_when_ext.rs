// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::ordered_merge::indexed_ordered_merge::IndexedOrderedMerge;
use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt::Debug;
use core::pin::Pin;
use fluxion_core::fluxion::Fluxion;
use fluxion_core::fluxion_mutex::FluxionMutex;
use fluxion_core::into_stream::IntoStream;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_send_stream::MaybeSendStream;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use futures::{Stream, StreamExt};

/// The `take_latest_when` operator.
pub trait TakeLatestWhenExt<T>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    /// Emits the source's latest value each time `filter_stream` emits a value that passes
    /// `filter`.
    ///
    /// The source and `filter_stream` are merged by [`IndexedOrderedMerge`]: one item held per
    /// stream, the smallest timestamp among the items ready first, never waiting for a pending
    /// stream. It keeps only the source's latest value; a source value emits nothing. When a
    /// `filter_stream` value arrives, `filter` is called with that value alone: if it returns
    /// `true` and a source value is held, the source value is emitted. The held value is not
    /// consumed, so every passing trigger emits it again, and source values between two triggers
    /// are not buffered: only the last one is kept. A trigger that comes before any source value,
    /// or fails `filter`, emits nothing and is not remembered. The stream ends when both inputs
    /// have ended; after the source ends, passing triggers go on emitting its last value.
    ///
    /// # Errors
    ///
    /// An error from either stream is passed on, the held source value is kept, and the operator
    /// goes on.
    ///
    /// # Timestamps
    ///
    /// An emitted value carries the timestamp of the trigger that caused it, not the source's.
    ///
    /// # Runtimes
    ///
    /// Every runtime.
    ///
    /// # Example
    ///
    /// ```
    /// use fluxion_core::stream_item::StreamItem;
    /// use fluxion_rx::stream::take_latest_when::take_latest_when_ext::TakeLatestWhenExt;
    /// use fluxion_test_utils::helpers::test_channel;
    /// use fluxion_test_utils::sequenced::Sequenced;
    /// use futures::{FutureExt, StreamExt};
    ///
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() -> anyhow::Result<()> {
    /// let (sensor_tx, sensor) = test_channel::<Sequenced<i32>>();
    /// let (tick_tx, ticks) = test_channel::<Sequenced<i32>>();
    /// let mut sampled = sensor.take_latest_when(ticks, |tick| *tick > 0);
    ///
    /// sensor_tx.unbounded_send(Sequenced::with_timestamp(10, 1))?;
    /// sensor_tx.unbounded_send(Sequenced::with_timestamp(11, 2))?;
    /// tick_tx.unbounded_send(Sequenced::with_timestamp(1, 3))?;
    /// let expected = Sequenced::with_timestamp(11, 3);
    /// assert_eq!(sampled.next().await, Some(StreamItem::Value(expected)));
    ///
    /// tick_tx.unbounded_send(Sequenced::with_timestamp(0, 4))?;
    /// assert!(sampled.next().now_or_never().is_none());
    ///
    /// tick_tx.unbounded_send(Sequenced::with_timestamp(1, 5))?;
    /// let expected = Sequenced::with_timestamp(11, 5);
    /// assert_eq!(sampled.next().await, Some(StreamItem::Value(expected)));
    /// # Ok(())
    /// # }
    /// ```
    fn take_latest_when<IS>(
        self,
        filter_stream: IS,
        filter: impl Fn(&T::Inner) -> bool + MaybeSend + MaybeSync + 'static,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync
    where
        IS: IntoStream<Item = StreamItem<T>>,
        IS::Stream: MaybeSend + MaybeSync + 'static;
}

impl<T, S> TakeLatestWhenExt<T> for S
where
    S: Stream<Item = StreamItem<T>> + Unpin + MaybeSend + MaybeSync + 'static,
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    fn take_latest_when<IS>(
        self,
        filter_stream: IS,
        filter: impl Fn(&T::Inner) -> bool + MaybeSend + MaybeSync + 'static,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync
    where
        IS: IntoStream<Item = StreamItem<T>>,
        IS::Stream: MaybeSend + MaybeSync + 'static,
    {
        let streams: Vec<Pin<Box<dyn MaybeSendStream<Item = StreamItem<T>>>>> =
            vec![Box::pin(self), Box::pin(filter_stream.into_stream())];

        let source_value = Arc::new(FluxionMutex::new(None));
        let filter = Arc::new(filter);

        let combined_stream = IndexedOrderedMerge::new(streams).filter_map(move |(item, index)| {
            let source_value = Arc::clone(&source_value);
            let filter = Arc::clone(&filter);
            async move {
                match item {
                    StreamItem::Value(ordered_value) => match index {
                        0 => {
                            let mut source = source_value.lock();
                            *source = Some(ordered_value);
                            None
                        }
                        1 => {
                            let source = source_value.lock();

                            let filter_inner = ordered_value.clone().into_inner();

                            if filter(&filter_inner) {
                                source.as_ref().map(|src| {
                                    StreamItem::Value(T::with_timestamp(
                                        src.clone().into_inner(),
                                        ordered_value.timestamp(),
                                    ))
                                })
                            } else {
                                None
                            }
                        }
                        _ => None,
                    },
                    StreamItem::Error(e) => Some(StreamItem::Error(e)),
                }
            }
        });

        Box::pin(combined_stream)
    }
}

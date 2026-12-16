// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::ordered_merge::indexed_ordered_merge::IndexedOrderedMerge;
use crate::stream::combine_latest::intermediate_state::IntermediateState;
use crate::stream::combined_state::CombinedState;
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
use fluxion_core::timestamped::Timestamped;
use futures::future::ready;
use futures::{Stream, StreamExt};

type PinnedStreams<T> = Vec<Pin<Box<dyn MaybeSendStream<Item = StreamItem<T>> + 'static>>>;

/// The `combine_latest` operator.
pub trait CombineLatestExt<T>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Clone + Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    /// Emits a [`CombinedState`] of the latest value of every stream, each time one of them
    /// emits a value, once every stream has emitted one.
    ///
    /// `self` and `others` are merged by [`IndexedOrderedMerge`]: one item held per stream, the
    /// smallest timestamp among the items ready first, never waiting for a pending stream. Each
    /// value replaces its stream's slot. Until every stream has a value nothing is emitted, and
    /// earlier values are overwritten, not buffered. From then on, each value builds a
    /// `CombinedState` of every stream's latest value in stream order (`self` first, then
    /// `others` in their order) and calls `filter` with it; the state is emitted if `filter`
    /// returns `true`. A rejected value stays in its slot. A stream that ends keeps its last value
    /// in the state; if one ends before its first value, no state is ever emitted. The stream
    /// ends when every input has ended.
    ///
    /// # Errors
    ///
    /// An error from any stream is passed on, without touching the state or calling `filter`,
    /// and the operator goes on.
    ///
    /// # Timestamps
    ///
    /// The `CombinedState` carries the timestamp of the value that triggered it; each value in
    /// it keeps its own.
    ///
    /// # Runtimes
    ///
    /// Every runtime.
    ///
    /// # Example
    ///
    /// ```
    /// use fluxion_core::stream_item::StreamItem;
    /// use fluxion_rx::stream::combine_latest::combine_latest_ext::CombineLatestExt;
    /// use fluxion_rx::stream::combined_state::CombinedState;
    /// use fluxion_test_utils::helpers::test_channel;
    /// use fluxion_test_utils::sequenced::Sequenced;
    /// use futures::{FutureExt, StreamExt};
    ///
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() -> anyhow::Result<()> {
    /// let (price_tx, prices) = test_channel::<Sequenced<i32>>();
    /// let (volume_tx, volumes) = test_channel::<Sequenced<i32>>();
    /// let mut combined = prices.combine_latest(vec![volumes], |state| state.values()[0] > 0);
    ///
    /// price_tx.unbounded_send(Sequenced::with_timestamp(10, 1))?;
    /// assert!(combined.next().now_or_never().is_none());
    ///
    /// volume_tx.unbounded_send(Sequenced::with_timestamp(500, 2))?;
    /// let expected = CombinedState::new(vec![(10, 1), (500, 2)], 2);
    /// assert_eq!(combined.next().await, Some(StreamItem::Value(expected)));
    ///
    /// price_tx.unbounded_send(Sequenced::with_timestamp(0, 3))?;
    /// assert!(combined.next().now_or_never().is_none());
    ///
    /// price_tx.unbounded_send(Sequenced::with_timestamp(12, 4))?;
    /// let expected = CombinedState::new(vec![(12, 4), (500, 2)], 4);
    /// assert_eq!(combined.next().await, Some(StreamItem::Value(expected)));
    /// # Ok(())
    /// # }
    /// ```
    fn combine_latest<IS>(
        self,
        others: Vec<IS>,
        filter: impl Fn(&CombinedState<T::Inner, T::Timestamp>) -> bool
            + MaybeSend
            + MaybeSync
            + 'static,
    ) -> impl Stream<Item = StreamItem<CombinedState<T::Inner, T::Timestamp>>>
           + Unpin
           + MaybeSend
           + MaybeSync
    where
        IS: IntoStream<Item = StreamItem<T>>,
        IS::Stream: Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync + 'static,
        CombinedState<T::Inner, T::Timestamp>: Timestamped<Inner = CombinedState<T::Inner, T::Timestamp>, Timestamp = T::Timestamp>
            + MaybeSend
            + MaybeSync
            + 'static;
}

impl<T, S> CombineLatestExt<T> for S
where
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Clone + Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
    S: Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync + 'static,
    CombinedState<T::Inner, T::Timestamp>: Timestamped<Inner = CombinedState<T::Inner, T::Timestamp>, Timestamp = T::Timestamp>
        + MaybeSend
        + MaybeSync
        + 'static,
{
    fn combine_latest<IS>(
        self,
        others: Vec<IS>,
        filter: impl Fn(&CombinedState<T::Inner, T::Timestamp>) -> bool
            + MaybeSend
            + MaybeSync
            + 'static,
    ) -> impl Stream<Item = StreamItem<CombinedState<T::Inner, T::Timestamp>>>
           + Unpin
           + MaybeSend
           + MaybeSync
    where
        IS: IntoStream<Item = StreamItem<T>>,
        IS::Stream: Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync + 'static,
        CombinedState<T::Inner, T::Timestamp>:
            Timestamped<Inner = CombinedState<T::Inner, T::Timestamp>, Timestamp = T::Timestamp>,
    {
        use StreamItem;
        let mut streams: PinnedStreams<T> = vec![];

        streams.push(Box::pin(self));
        for into_stream in others {
            let stream = into_stream.into_stream();
            streams.push(Box::pin(stream));
        }

        let num_streams = streams.len();
        let state = Arc::new(FluxionMutex::new(IntermediateState::new(num_streams)));

        let combined_stream = IndexedOrderedMerge::new(streams)
            .filter_map({
                let state = Arc::clone(&state);

                move |(item, index)| {
                    let state = Arc::clone(&state);
                    async move {
                        match item {
                            StreamItem::Value(value) => {
                                let mut guard = state.lock();
                                guard.insert(index, value);

                                if guard.is_complete() {
                                    Some(StreamItem::Value(guard.clone()))
                                } else {
                                    None
                                }
                            }
                            StreamItem::Error(e) => Some(StreamItem::Error(e)),
                        }
                    }
                }
            })
            .map(|item| {
                item.map(|state| {
                    let value_timestamp_pairs: Vec<(T::Inner, T::Timestamp)> = state
                        .get_ordered_values()
                        .iter()
                        .map(|ordered_val| {
                            (ordered_val.clone().into_inner(), ordered_val.timestamp())
                        })
                        .collect();
                    let timestamp = state.last_timestamp().expect("State must have timestamp");
                    CombinedState::new(value_timestamp_pairs, timestamp)
                })
            })
            .filter(move |item| match item {
                StreamItem::Value(combined_state) => ready(filter(combined_state)),
                StreamItem::Error(_) => ready(true),
            });

        Box::pin(combined_stream)
    }
}

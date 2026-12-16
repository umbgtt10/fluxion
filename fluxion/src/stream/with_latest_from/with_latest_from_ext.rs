// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::ordered_merge::indexed_ordered_merge::IndexedOrderedMerge;
use crate::stream::combined_state::CombinedState;
use crate::stream::with_latest_from::intermediate_state::IntermediateState;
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

type PinnedStream<T> = Pin<Box<dyn MaybeSendStream<Item = StreamItem<T>> + 'static>>;

/// The `with_latest_from` operator.
pub trait WithLatestFromExt<T>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    /// Emits `result_selector`'s result for each value of this stream, the primary, taken with
    /// the latest value of `other`.
    ///
    /// It takes one other stream and a selector. The two streams are merged by
    /// [`IndexedOrderedMerge`]: one item held per stream, the smallest timestamp among the items
    /// ready first, never waiting for a pending stream. It keeps the latest value of each. A value
    /// of `other` replaces its slot and emits nothing. A primary value replaces its slot too; if
    /// `other` has a value, `result_selector` is called with a [`CombinedState`] of
    /// `[primary, other]`, each with its own timestamp, and its result is emitted. Primary values
    /// that arrive before `other` has one are dropped, not buffered. The stream ends when both
    /// inputs have ended; once the primary has ended, only `other`'s errors are emitted.
    ///
    /// # Errors
    ///
    /// An error from either stream is passed on, without touching the state or calling
    /// `result_selector`, and the operator goes on.
    ///
    /// # Timestamps
    ///
    /// The `CombinedState` given to `result_selector` carries the primary value's timestamp. The
    /// emitted item is what `result_selector` returns, with the timestamp it sets: build it with
    /// `state.timestamp()` to keep the primary's.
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
    /// use fluxion_rx::stream::with_latest_from::with_latest_from_ext::WithLatestFromExt;
    /// use fluxion_test_utils::helpers::test_channel;
    /// use fluxion_test_utils::sequenced::Sequenced;
    /// use futures::{FutureExt, StreamExt};
    ///
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() -> anyhow::Result<()> {
    /// let (order_tx, orders) = test_channel::<Sequenced<i32>>();
    /// let (rate_tx, rates) = test_channel::<Sequenced<i32>>();
    /// let mut priced = orders.with_latest_from(rates, |state| {
    ///     Sequenced::with_timestamp(state.values()[0] * state.values()[1], state.timestamp())
    /// });
    ///
    /// order_tx.unbounded_send(Sequenced::with_timestamp(3, 1))?;
    /// rate_tx.unbounded_send(Sequenced::with_timestamp(10, 2))?;
    /// assert!(priced.next().now_or_never().is_none());
    ///
    /// order_tx.unbounded_send(Sequenced::with_timestamp(4, 3))?;
    /// let expected = Sequenced::with_timestamp(40, 3);
    /// assert_eq!(priced.next().await, Some(StreamItem::Value(expected)));
    ///
    /// rate_tx.unbounded_send(Sequenced::with_timestamp(20, 4))?;
    /// assert!(priced.next().now_or_never().is_none());
    /// # Ok(())
    /// # }
    /// ```
    fn with_latest_from<IS, R>(
        self,
        other: IS,
        result_selector: impl Fn(&CombinedState<T::Inner, T::Timestamp>) -> R
            + MaybeSend
            + MaybeSync
            + 'static,
    ) -> impl Stream<Item = StreamItem<R>>
    where
        IS: IntoStream<Item = StreamItem<T>>,
        IS::Stream: MaybeSend + MaybeSync + 'static,
        R: Fluxion,
        R::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
        R::Timestamp: From<T::Timestamp> + Debug + Ord + Copy + MaybeSend + MaybeSync + 'static;
}

impl<T, S> WithLatestFromExt<T> for S
where
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
    S: Stream<Item = StreamItem<T>> + Sized + Unpin + MaybeSend + MaybeSync + 'static,
{
    fn with_latest_from<IS, R>(
        self,
        other: IS,
        result_selector: impl Fn(&CombinedState<T::Inner, T::Timestamp>) -> R
            + MaybeSend
            + MaybeSync
            + 'static,
    ) -> impl Stream<Item = StreamItem<R>>
    where
        IS: IntoStream<Item = StreamItem<T>>,
        IS::Stream: MaybeSend + MaybeSync + 'static,
        R: Fluxion,
        R::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
        R::Timestamp: From<T::Timestamp> + Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
    {
        let streams: Vec<PinnedStream<T>> = vec![Box::pin(self), Box::pin(other.into_stream())];

        let num_streams = streams.len();
        let state = Arc::new(FluxionMutex::new(IntermediateState::new(num_streams)));
        let selector = Arc::new(result_selector);

        let combined_stream = IndexedOrderedMerge::new(streams).filter_map({
            let state = Arc::clone(&state);
            let selector = Arc::clone(&selector);

            move |(item, stream_index)| {
                let state = Arc::clone(&state);
                let selector = Arc::clone(&selector);

                async move {
                    match item {
                        StreamItem::Value(value) => {
                            let timestamp = value.timestamp();
                            let mut guard = state.lock();
                            guard.insert(stream_index, value);

                            if guard.is_complete() && stream_index == 0 {
                                let values = guard.get_values();

                                let combined_state = CombinedState::new(
                                    vec![
                                        (values[0].clone().into_inner(), values[0].timestamp()),
                                        (values[1].clone().into_inner(), values[1].timestamp()),
                                    ],
                                    timestamp,
                                );

                                let result = selector(&combined_state);

                                Some(StreamItem::Value(result))
                            } else {
                                None
                            }
                        }
                        StreamItem::Error(e) => Some(StreamItem::Error(e)),
                    }
                }
            }
        });

        Box::pin(combined_stream)
    }
}

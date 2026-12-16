// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::ordered_merge::indexed_ordered_merge::IndexedOrderedMerge;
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
use futures::{Stream, StreamExt};

type SharedState<V, TS> = Arc<FluxionMutex<Option<(V, TS)>>>;

/// The `emit_when` operator.
pub trait EmitWhenExt<T>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    /// Emits the source's latest value each time a new value from either stream makes the
    /// latest pair pass `filter`.
    ///
    /// The source and `filter_stream` are merged by [`IndexedOrderedMerge`]: one item held per
    /// stream, the smallest timestamp among the items ready first, never waiting for a pending
    /// stream. It keeps only the latest value of each, with its timestamp: nothing is buffered.
    /// Once both have a value, every new value from either stream calls `filter` with a
    /// [`CombinedState`] of `[source, filter_stream]`:
    /// - a source value that passes is emitted;
    /// - a `filter_stream` value that passes emits the held source value again, so one source
    ///   value can be emitted many times;
    /// - a value that fails emits nothing, and still replaces the latest value of its stream.
    ///
    /// A value that arrives before the other stream has one is kept and emits nothing. The stream
    /// ends when both inputs have ended; after the source ends, `filter_stream` values that pass
    /// go on emitting its last value.
    ///
    /// # Errors
    ///
    /// An error from either stream is passed on, without touching the held values or calling
    /// `filter`, and the operator goes on.
    ///
    /// # Timestamps
    ///
    /// A value emitted on a source value carries the source value's timestamp; one emitted on a
    /// `filter_stream` value carries that value's timestamp. The `CombinedState` given to
    /// `filter` carries the timestamp of the value that triggered it.
    ///
    /// # Runtimes
    ///
    /// Every runtime.
    ///
    /// # Example
    ///
    /// ```
    /// use fluxion_core::stream_item::StreamItem;
    /// use fluxion_rx::stream::emit_when::emit_when_ext::EmitWhenExt;
    /// use fluxion_test_utils::helpers::test_channel;
    /// use fluxion_test_utils::sequenced::Sequenced;
    /// use futures::{FutureExt, StreamExt};
    ///
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() -> anyhow::Result<()> {
    /// let (price_tx, prices) = test_channel::<Sequenced<i32>>();
    /// let (limit_tx, limits) = test_channel::<Sequenced<i32>>();
    /// let mut alerts = prices.emit_when(limits, |state| state.values()[0] > state.values()[1]);
    ///
    /// limit_tx.unbounded_send(Sequenced::with_timestamp(100, 1))?;
    /// price_tx.unbounded_send(Sequenced::with_timestamp(90, 2))?;
    /// assert!(alerts.next().now_or_never().is_none());
    ///
    /// price_tx.unbounded_send(Sequenced::with_timestamp(110, 3))?;
    /// let expected = Sequenced::with_timestamp(110, 3);
    /// assert_eq!(alerts.next().await, Some(StreamItem::Value(expected)));
    ///
    /// limit_tx.unbounded_send(Sequenced::with_timestamp(105, 4))?;
    /// let expected = Sequenced::with_timestamp(110, 4);
    /// assert_eq!(alerts.next().await, Some(StreamItem::Value(expected)));
    /// # Ok(())
    /// # }
    /// ```
    fn emit_when<IS>(
        self,
        filter_stream: IS,
        filter: impl Fn(&CombinedState<T::Inner, T::Timestamp>) -> bool
            + MaybeSend
            + MaybeSync
            + 'static,
    ) -> impl Stream<Item = StreamItem<T>>
    where
        IS: IntoStream<Item = StreamItem<T>>,
        IS::Stream: MaybeSend + MaybeSync + 'static;
}

impl<T, S> EmitWhenExt<T> for S
where
    S: Stream<Item = StreamItem<T>> + Unpin + MaybeSend + MaybeSync + 'static,
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    fn emit_when<IS>(
        self,
        filter_stream: IS,
        filter: impl Fn(&CombinedState<T::Inner, T::Timestamp>) -> bool
            + MaybeSend
            + MaybeSync
            + 'static,
    ) -> impl Stream<Item = StreamItem<T>>
    where
        IS: IntoStream<Item = StreamItem<T>>,
        IS::Stream: MaybeSend + MaybeSync + 'static,
    {
        let streams: Vec<Pin<Box<dyn MaybeSendStream<Item = StreamItem<T>>>>> =
            vec![Box::pin(self), Box::pin(filter_stream.into_stream())];

        let source_value: SharedState<T::Inner, T::Timestamp> = Arc::new(FluxionMutex::new(None));
        let filter_value: SharedState<T::Inner, T::Timestamp> = Arc::new(FluxionMutex::new(None));
        let filter = Arc::new(filter);

        let combined_stream = IndexedOrderedMerge::new(streams).filter_map(move |(item, index)| {
            let source_value = Arc::clone(&source_value);
            let filter_value = Arc::clone(&filter_value);
            let filter = Arc::clone(&filter);
            async move {
                match item {
                    StreamItem::Value(ordered_value) => match index {
                        0 => {
                            let mut source = source_value.lock();
                            let filter_val = filter_value.lock();

                            let timestamp = ordered_value.timestamp();
                            *source = Some((ordered_value.clone().into_inner(), timestamp));

                            if let Some((src, src_ts)) = source.as_ref() {
                                if let Some((filt, filt_ts)) = filter_val.as_ref() {
                                    let combined_state = CombinedState::new(
                                        vec![(src.clone(), *src_ts), (filt.clone(), *filt_ts)],
                                        timestamp,
                                    );
                                    if filter(&combined_state) {
                                        Some(StreamItem::Value(T::with_timestamp(
                                            src.clone(),
                                            *src_ts,
                                        )))
                                    } else {
                                        None
                                    }
                                } else {
                                    None
                                }
                            } else {
                                None
                            }
                        }
                        1 => {
                            let mut filter_val = filter_value.lock();
                            let source = source_value.lock();

                            let timestamp = ordered_value.timestamp();
                            *filter_val = Some((ordered_value.clone().into_inner(), timestamp));

                            if let Some((src, src_ts)) = source.as_ref() {
                                if let Some((filt, filt_ts)) = filter_val.as_ref() {
                                    let combined_state = CombinedState::new(
                                        vec![(src.clone(), *src_ts), (filt.clone(), *filt_ts)],
                                        timestamp,
                                    );
                                    if filter(&combined_state) {
                                        Some(StreamItem::Value(T::with_timestamp(
                                            src.clone(),
                                            *filt_ts,
                                        )))
                                    } else {
                                        None
                                    }
                                } else {
                                    None
                                }
                            } else {
                                None
                            }
                        }
                        _ => {
                            warn!("emit_when: unexpected stream index {} — ignoring", index);
                            None
                        }
                    },
                    StreamItem::Error(e) => Some(StreamItem::Error(e)),
                }
            }
        });

        Box::pin(combined_stream)
    }
}

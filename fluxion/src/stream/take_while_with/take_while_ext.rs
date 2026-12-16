// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::ordered_merge::indexed_ordered_merge::IndexedOrderedMerge;
use crate::stream::take_while_with::take_while_item::TakeWhileItem;
use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt::Debug;
use core::pin::Pin;
use fluxion_core::fluxion::Fluxion;
use fluxion_core::fluxion_mutex::FluxionMutex;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_send_stream::MaybeSendStream;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use futures::stream::StreamExt;
use futures::Stream;

type PinnedStream<T> = Pin<Box<dyn MaybeSendStream<Item = StreamItem<T>> + 'static>>;

/// The `take_while_with` operator.
pub trait TakeWhileExt<TItem, TFilter, S>: Stream<Item = StreamItem<TItem>> + Sized
where
    TItem: Fluxion,
    TItem::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    TItem::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
    TFilter: Fluxion<Timestamp = TItem::Timestamp>,
    TFilter::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    S: Stream<Item = StreamItem<TFilter>> + MaybeSend + MaybeSync + 'static,
{
    /// Emits the source's values while the latest value of `filter_stream` passes `filter`; the
    /// first source value that finds it failing stops every later value.
    ///
    /// The source and `filter_stream` are merged by [`IndexedOrderedMerge`]: one item held per
    /// stream, the smallest timestamp among the items ready first, never waiting for a pending
    /// stream. The two may carry different types with the same timestamp type. It keeps only the
    /// latest `filter_stream` value, which emits nothing and is not tested when it arrives. Each
    /// source value tests it: with no filter value yet, the source value is dropped, not
    /// buffered; if `filter` returns `true` it is emitted; if `false` it is dropped and the
    /// operator stops. Once stopped, every later value of either stream is dropped, even if the
    /// filter value passes again. Stopping does not end the stream: it ends when both inputs have
    /// ended.
    ///
    /// # Errors
    ///
    /// An error from either stream is passed on, even after the operator has stopped, and the
    /// operator goes on.
    ///
    /// # Timestamps
    ///
    /// Each emitted value is the source item itself, with its own timestamp.
    ///
    /// # Runtimes
    ///
    /// Every runtime.
    ///
    /// # Example
    ///
    /// ```
    /// use fluxion_core::stream_item::StreamItem;
    /// use fluxion_rx::stream::take_while_with::take_while_ext::TakeWhileExt;
    /// use fluxion_test_utils::helpers::test_channel;
    /// use fluxion_test_utils::sequenced::Sequenced;
    /// use futures::{FutureExt, StreamExt};
    ///
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() -> anyhow::Result<()> {
    /// let (reading_tx, readings) = test_channel::<Sequenced<i32>>();
    /// let (open_tx, open) = test_channel::<Sequenced<bool>>();
    /// let mut gated = readings.take_while_with(open, |open| *open);
    ///
    /// reading_tx.unbounded_send(Sequenced::with_timestamp(1, 1))?;
    /// open_tx.unbounded_send(Sequenced::with_timestamp(true, 2))?;
    /// reading_tx.unbounded_send(Sequenced::with_timestamp(3, 3))?;
    /// let expected = Sequenced::with_timestamp(3, 3);
    /// assert_eq!(gated.next().await, Some(StreamItem::Value(expected)));
    ///
    /// open_tx.unbounded_send(Sequenced::with_timestamp(false, 4))?;
    /// reading_tx.unbounded_send(Sequenced::with_timestamp(5, 5))?;
    /// open_tx.unbounded_send(Sequenced::with_timestamp(true, 6))?;
    /// reading_tx.unbounded_send(Sequenced::with_timestamp(7, 7))?;
    /// assert!(gated.next().now_or_never().is_none());
    ///
    /// drop(reading_tx);
    /// drop(open_tx);
    /// assert_eq!(gated.next().await, None);
    /// # Ok(())
    /// # }
    /// ```
    fn take_while_with(
        self,
        filter_stream: S,
        filter: impl Fn(&TFilter::Inner) -> bool + MaybeSend + MaybeSync + 'static,
    ) -> impl Stream<Item = StreamItem<TItem>>;
}

impl<TItem, TFilter, S, P> TakeWhileExt<TItem, TFilter, S> for P
where
    P: Stream<Item = StreamItem<TItem>> + Unpin + MaybeSend + MaybeSync + 'static,
    TItem: Fluxion,
    TItem::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    TItem::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
    TFilter: Fluxion<Timestamp = TItem::Timestamp>,
    TFilter::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    S: Stream<Item = StreamItem<TFilter>> + MaybeSend + MaybeSync + 'static,
{
    fn take_while_with(
        self,
        filter_stream: S,
        filter: impl Fn(&TFilter::Inner) -> bool + MaybeSend + MaybeSync + 'static,
    ) -> impl Stream<Item = StreamItem<TItem>> {
        let filter = Arc::new(filter);

        let source_stream =
            self.map(|item| item.map(|value| TakeWhileItem::<TItem, TFilter>::Source(value)));

        let filter_stream = filter_stream
            .map(|item| item.map(|value| TakeWhileItem::<TItem, TFilter>::Filter(value)));

        let streams: Vec<PinnedStream<TakeWhileItem<TItem, TFilter>>> =
            vec![Box::pin(source_stream), Box::pin(filter_stream)];

        let state = Arc::new(FluxionMutex::new((None::<TFilter::Inner>, false)));

        let combined_stream = IndexedOrderedMerge::new(streams).filter_map({
            let state = Arc::clone(&state);
            move |(stream_item, _index)| {
                let state = Arc::clone(&state);
                let filter = Arc::clone(&filter);

                async move {
                    match stream_item {
                        StreamItem::Error(e) => Some(StreamItem::Error(e)),
                        StreamItem::Value(item) => {
                            let mut guard = state.lock();
                            let (filter_state, terminated) = &mut *guard;

                            if *terminated {
                                return None;
                            }

                            match item {
                                TakeWhileItem::Filter(filter_val) => {
                                    *filter_state = Some(filter_val.clone().into_inner());
                                    None
                                }
                                TakeWhileItem::Source(source_val) => {
                                    filter_state.as_ref().map_or_else(
                                        || None,
                                        |fval| {
                                            if filter(fval) {
                                                Some(StreamItem::Value(source_val.clone()))
                                            } else {
                                                *terminated = true;
                                                None
                                            }
                                        },
                                    )
                                }
                            }
                        }
                    }
                }
            }
        });

        Box::pin(combined_stream)
    }
}

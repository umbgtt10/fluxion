// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use alloc::sync::Arc;
use core::fmt::Debug;
use fluxion_core::fluxion::Fluxion;
use fluxion_core::fluxion_mutex::FluxionMutex;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use futures::{future::ready, Stream, StreamExt};

/// The [`scan_ordered`](ScanOrderedExt::scan_ordered) operator, on every stream of
/// [`StreamItem`]s.
pub trait ScanOrderedExt<T>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    /// Emits, for each value, what the accumulator returns for it.
    ///
    /// The accumulator receives the state (`&mut Acc`, starting at `initial`) and the value's
    /// inner value, and returns the inner value of the item to emit; `scan_ordered` stamps it.
    /// The output type `Out` may differ from the input and is named on the call:
    /// `scan_ordered::<Sequenced<i64>, _, _>`. Each value gives exactly one item, emitted at once:
    /// nothing is dropped, buffered or reordered. The state lives as long as the stream, which
    /// ends when the source ends.
    ///
    /// # Errors
    ///
    /// An `Error` item is passed on without calling the accumulator. The state is kept, and the
    /// stream continues.
    ///
    /// # Timestamps
    ///
    /// Each item carries the timestamp of the value it was computed from, converted through
    /// `Out::Timestamp: From<T::Timestamp>`.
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
    /// use fluxion_rx::stream::scan_ordered::scan_ordered_ext::ScanOrderedExt;
    /// use fluxion_test_utils::helpers::test_channel_with_errors;
    /// use fluxion_test_utils::sequenced::Sequenced;
    /// use futures::StreamExt;
    ///
    /// # use anyhow::Result;
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() -> Result<()> {
    /// let (tx, source) = test_channel_with_errors::<Sequenced<i32>>();
    /// let totals = source.scan_ordered::<Sequenced<i64>, _, _>(0_i64, |total, n| {
    ///     *total += i64::from(*n);
    ///     *total
    /// });
    ///
    /// tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 1)))?;
    /// tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("bad reading")))?;
    /// tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(20, 3)))?;
    /// drop(tx);
    ///
    /// let items: Vec<_> = totals.collect().await;
    /// assert_eq!(items.len(), 3);
    /// assert_eq!(items[0], StreamItem::Value(Sequenced::with_timestamp(10, 1)));
    /// assert!(items[1].is_error());
    /// assert_eq!(items[2], StreamItem::Value(Sequenced::with_timestamp(30, 3)));
    /// # Ok(())
    /// # }
    /// ```
    fn scan_ordered<Out, Acc, F>(
        self,
        initial: Acc,
        accumulator: F,
    ) -> impl Stream<Item = StreamItem<Out>>
    where
        Acc: MaybeSend + MaybeSync + 'static,
        Out: Fluxion,
        Out::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
        Out::Timestamp: From<T::Timestamp> + Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
        F: FnMut(&mut Acc, &T::Inner) -> Out::Inner + MaybeSend + MaybeSync + 'static;
}

impl<T, S> ScanOrderedExt<T> for S
where
    S: Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync + Sized + 'static,
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    fn scan_ordered<Out, Acc, F>(
        self,
        initial: Acc,
        accumulator: F,
    ) -> impl Stream<Item = StreamItem<Out>>
    where
        Acc: MaybeSend + MaybeSync + 'static,
        Out: Fluxion,
        Out::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
        Out::Timestamp: From<T::Timestamp> + Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
        F: FnMut(&mut Acc, &T::Inner) -> Out::Inner + MaybeSend + MaybeSync + 'static,
    {
        let state = Arc::new(FluxionMutex::new((initial, accumulator)));

        let result = self.then(move |item| {
            let state = Arc::clone(&state);
            ready(match item {
                StreamItem::Value(value) => {
                    let timestamp = value.timestamp();
                    let inner = value.into_inner();

                    let mut guard = state.lock();
                    let (acc, ref mut f) = &mut *guard;
                    let output = f(acc, &inner);
                    StreamItem::Value(Out::with_timestamp(output, timestamp.into()))
                }
                StreamItem::Error(e) => StreamItem::Error(e),
            })
        });

        result
    }
}

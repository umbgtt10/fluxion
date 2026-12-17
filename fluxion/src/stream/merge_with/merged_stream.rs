// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::ordered_merge::indexed_ordered_merge::IndexedOrderedMerge;
use crate::stream::merge_with::deferred_value::DeferredValue;
use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec;
use core::fmt::Debug;
use core::marker::PhantomData;
use core::pin::Pin;
use fluxion_core::fluxion::Fluxion;
use fluxion_core::fluxion_mutex::FluxionMutex;
use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_send_stream::MaybeSendStream;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use fluxion_core::timestamped::Timestamped;
use futures::stream::{empty, Empty, Stream, StreamExt};
use futures::task::{Context, Poll};
use pin_project::pin_project;

/// The stream of the `merge_with` operator: inputs merged by timestamp, each value mapped through
/// a state they share.
///
/// Start one with [`seed`](MergedStream::seed) and add inputs with
/// [`merge_with`](MergedStream::merge_with).
#[pin_project]
pub struct MergedStream<S, State, Item> {
    #[pin]
    inner: S,
    state: Arc<FluxionMutex<State>>,
    _marker: PhantomData<Item>,
}

impl<State> MergedStream<Empty<StreamItem<()>>, State, ()>
where
    State: MaybeSend + MaybeSync + 'static,
{
    /// Creates a `MergedStream` with no input and the shared state `initial_state`.
    ///
    /// `OutWrapper` is the timestamped type of the items it will emit. Alone it emits nothing and
    /// ends at once; add inputs with [`merge_with`](MergedStream::merge_with).
    pub fn seed<OutWrapper>(
        initial_state: State,
    ) -> MergedStream<Empty<StreamItem<DeferredValue<State, OutWrapper>>>, State, OutWrapper>
    where
        State: MaybeSend + MaybeSync + 'static,
        OutWrapper: Timestamped + Unpin + MaybeSend + MaybeSync + 'static,
    {
        MergedStream {
            inner: empty::<StreamItem<DeferredValue<State, OutWrapper>>>(),
            state: Arc::new(FluxionMutex::new(initial_state)),
            _marker: PhantomData,
        }
    }
}

impl<S, State, Item> MergedStream<S, State, Item>
where
    S: Stream<Item = StreamItem<DeferredValue<State, Item>>> + MaybeSend + MaybeSync + 'static,
    State: MaybeSend + MaybeSync + 'static,
    Item: Fluxion,
    <Item as Timestamped>::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    <Item as HasTimestamp>::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    /// Adds `new_stream` as an input: each of its values is passed to `process_fn` with the
    /// shared state, and the result is emitted.
    ///
    /// Every input of one `MergedStream`, across all its `merge_with` calls, shares the state
    /// given to [`seed`](MergedStream::seed). `process_fn` gets the value's inner value and
    /// `&mut` access to the state, and returns the inner value to emit. This stream and
    /// `new_stream` are merged by [`IndexedOrderedMerge`]: one item held per stream, the
    /// smallest timestamp among the items ready first, never waiting for a pending stream.
    /// `process_fn` runs as its value leaves the merge, so the state changes in the order the
    /// results are emitted. One `process_fn` serves every value of its input, so what it
    /// captures lasts from one value to the next. The stream ends when every input has ended.
    ///
    /// # Errors
    ///
    /// An error from any input is passed on without calling `process_fn`, and the stream goes
    /// on.
    ///
    /// # Timestamps
    ///
    /// Each result carries the timestamp of the value it was made from, converted with `Into`.
    ///
    /// # Runtimes
    ///
    /// Every runtime.
    ///
    /// # Example
    ///
    /// ```
    /// use fluxion_core::stream_item::StreamItem;
    /// use fluxion_rx::stream::merge_with::merged_stream::MergedStream;
    /// use fluxion_test_utils::helpers::test_channel;
    /// use fluxion_test_utils::sequenced::Sequenced;
    /// use futures::StreamExt;
    ///
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() -> anyhow::Result<()> {
    /// let (deposit_tx, deposits) = test_channel::<Sequenced<i32>>();
    /// let (withdrawal_tx, withdrawals) = test_channel::<Sequenced<i32>>();
    /// let mut balances = MergedStream::seed::<Sequenced<i32>>(0)
    ///     .merge_with(deposits, |amount, balance| { *balance += amount; *balance })
    ///     .merge_with(withdrawals, |amount, balance| { *balance -= amount; *balance });
    ///
    /// deposit_tx.unbounded_send(Sequenced::with_timestamp(100, 1))?;
    /// let expected = Sequenced::with_timestamp(100, 1);
    /// assert_eq!(balances.next().await, Some(StreamItem::Value(expected)));
    ///
    /// withdrawal_tx.unbounded_send(Sequenced::with_timestamp(30, 2))?;
    /// let expected = Sequenced::with_timestamp(70, 2);
    /// assert_eq!(balances.next().await, Some(StreamItem::Value(expected)));
    ///
    /// drop(deposit_tx);
    /// drop(withdrawal_tx);
    /// assert_eq!(balances.next().await, None);
    /// # Ok(())
    /// # }
    /// ```
    pub fn merge_with<NewStream, NewItem, F>(
        self,
        new_stream: NewStream,
        process_fn: F,
    ) -> MergedStream<impl Stream<Item = StreamItem<DeferredValue<State, Item>>>, State, Item>
    where
        NewStream: Stream<Item = StreamItem<NewItem>> + MaybeSend + MaybeSync + 'static,
        NewItem: Fluxion,
        <NewItem as Timestamped>::Inner:
            Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
        <NewItem as HasTimestamp>::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
        F: FnMut(<NewItem as Timestamped>::Inner, &mut State) -> <Item as Timestamped>::Inner
            + MaybeSend
            + MaybeSync
            + 'static,
        Item: Fluxion,
        <Item as Timestamped>::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
        <Item as HasTimestamp>::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
        <NewItem as HasTimestamp>::Timestamp: Into<<Item as HasTimestamp>::Timestamp> + Copy,
    {
        let process_fn = Arc::new(FluxionMutex::new(process_fn));
        let new_stream_deferred = new_stream.map(move |stream_item| {
            stream_item.map(|value| {
                let timestamp = value.timestamp().into();
                let inner_value = value.into_inner();
                let process_fn = Arc::clone(&process_fn);
                DeferredValue::new(
                    timestamp,
                    Box::new(move |state: &FluxionMutex<State>| {
                        let mut state = state.lock();
                        let mut process_fn = process_fn.lock();
                        (*process_fn)(inner_value, &mut *state)
                    }),
                )
            })
        });

        let streams = vec![
            Box::pin(self.inner)
                as Pin<Box<dyn MaybeSendStream<Item = StreamItem<DeferredValue<State, Item>>>>>,
            Box::pin(new_stream_deferred)
                as Pin<Box<dyn MaybeSendStream<Item = StreamItem<DeferredValue<State, Item>>>>>,
        ];

        let merged_stream = IndexedOrderedMerge::new(streams).map(|(item, _index)| item);

        MergedStream {
            inner: merged_stream,
            state: self.state,
            _marker: PhantomData,
        }
    }
}

impl<S, State, Item> Stream for MergedStream<S, State, Item>
where
    S: Stream<Item = StreamItem<DeferredValue<State, Item>>>,
    Item: Timestamped,
{
    type Item = StreamItem<Item>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.project();
        let state = this.state;
        this.inner
            .poll_next(cx)
            .map(|next| next.map(|stream_item| stream_item.map(|deferred| deferred.resolve(state))))
    }
}

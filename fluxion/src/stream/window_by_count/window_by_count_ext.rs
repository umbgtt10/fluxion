// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::fmt::Debug;
use core::mem::take;
use fluxion_core::fluxion::Fluxion;
use fluxion_core::fluxion_mutex::FluxionMutex;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use futures::{Stream, StreamExt, future::ready, stream::once};

/// The [`window_by_count`](WindowByCountExt::window_by_count) operator, on every stream of
/// [`StreamItem`]s.
pub trait WindowByCountExt<T>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + 'static + MaybeSend + MaybeSync,
    T::Timestamp: Debug + Ord + Copy + 'static + MaybeSend + MaybeSync,
{
    /// Emits the values in windows of `n`: a `Vec` of their inner values, in arrival order.
    ///
    /// The operator holds the values of the window being filled. When it holds `n`, the window is
    /// emitted and the next one starts empty: windows do not overlap. When the source ends, a
    /// partial window is emitted as it is, and the stream ends. The output type is named on the
    /// call: an `Out` whose inner value is `Vec<T::Inner>`, as in
    /// `window_by_count::<Sequenced<Vec<i32>>>(3)`.
    ///
    /// # Panics
    ///
    /// At the call, when `n` is 0:
    ///
    /// ```should_panic
    /// use fluxion_rx::stream::window_by_count::window_by_count_ext::WindowByCountExt;
    /// use fluxion_test_utils::helpers::test_channel;
    /// use fluxion_test_utils::sequenced::Sequenced;
    ///
    /// let (_tx, source) = test_channel::<Sequenced<i32>>();
    /// let _windows = source.window_by_count::<Sequenced<Vec<i32>>>(0);
    /// ```
    ///
    /// # Errors
    ///
    /// An `Error` item drops the partial window, whose values are never emitted, and is passed
    /// on. The next value starts a new window, and the stream continues.
    ///
    /// # Timestamps
    ///
    /// A window carries the timestamp of its last value, complete or partial.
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
    /// use fluxion_rx::stream::window_by_count::window_by_count_ext::WindowByCountExt;
    /// use fluxion_test_utils::helpers::test_channel_with_errors;
    /// use fluxion_test_utils::sequenced::Sequenced;
    /// use futures::StreamExt;
    ///
    /// # use anyhow::Result;
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() -> Result<()> {
    /// let (tx, source) = test_channel_with_errors::<Sequenced<i32>>();
    /// let pairs = source.window_by_count::<Sequenced<Vec<i32>>>(2);
    ///
    /// for (n, timestamp) in [(1, 1), (2, 2), (3, 3)] {
    ///     tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(n, timestamp)))?;
    /// }
    /// tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("reset")))?;
    /// for (n, timestamp) in [(4, 5), (5, 6), (6, 7)] {
    ///     tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(n, timestamp)))?;
    /// }
    /// drop(tx);
    ///
    /// let items: Vec<_> = pairs.collect().await;
    /// assert_eq!(items.len(), 4);
    /// assert_eq!(items[0], StreamItem::Value(Sequenced::with_timestamp(vec![1, 2], 2)));
    /// assert!(items[1].is_error());
    /// assert_eq!(items[2], StreamItem::Value(Sequenced::with_timestamp(vec![4, 5], 6)));
    /// assert_eq!(items[3], StreamItem::Value(Sequenced::with_timestamp(vec![6], 7)));
    /// # Ok(())
    /// # }
    /// ```
    fn window_by_count<Out>(
        self,
        n: usize,
    ) -> impl Stream<Item = StreamItem<Out>> + MaybeSend + MaybeSync
    where
        Out: Fluxion<Inner = Vec<T::Inner>>,
        Out::Inner: Clone + Debug + Ord + Unpin + 'static + MaybeSend + MaybeSync,
        Out::Timestamp: From<T::Timestamp> + Debug + Ord + Copy + 'static + MaybeSend + MaybeSync;
}

impl<S, T> WindowByCountExt<T> for S
where
    S: Stream<Item = StreamItem<T>> + 'static + MaybeSend + MaybeSync,
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + 'static + MaybeSend + MaybeSync,
    T::Timestamp: Debug + Ord + Copy + 'static + MaybeSend + MaybeSync,
{
    fn window_by_count<Out>(
        self,
        n: usize,
    ) -> impl Stream<Item = StreamItem<Out>> + MaybeSend + MaybeSync
    where
        Out: Fluxion<Inner = Vec<T::Inner>>,
        Out::Inner: Clone + Debug + Ord + Unpin + 'static + MaybeSend + MaybeSync,
        Out::Timestamp: From<T::Timestamp> + Debug + Ord + Copy + 'static + MaybeSend + MaybeSync,
    {
        assert!(n >= 1, "window_by_count: window size must be at least 1");

        let state = Arc::new(FluxionMutex::new((
            Vec::with_capacity(n),
            None::<T::Timestamp>,
        )));

        let window_size = n;
        let state_clone = Arc::clone(&state);

        let main_stream = self.filter_map(move |item| {
            let state = Arc::clone(&state_clone);
            let window_size = window_size;

            ready(match item {
                StreamItem::Value(value) => {
                    let timestamp = value.timestamp();
                    let inner = value.into_inner();

                    let mut guard = state.lock();
                    let (buffer, last_ts) = &mut *guard;

                    buffer.push(inner);
                    *last_ts = Some(timestamp);

                    if buffer.len() >= window_size {
                        let window = take(buffer);
                        *buffer = Vec::with_capacity(window_size);
                        let ts = last_ts.take().expect("timestamp must exist");
                        Some(StreamItem::Value(Out::with_timestamp(window, ts.into())))
                    } else {
                        None
                    }
                }
                StreamItem::Error(e) => {
                    let mut guard = state.lock();
                    let (buffer, last_ts) = &mut *guard;
                    buffer.clear();
                    *last_ts = None;
                    Some(StreamItem::Error(e))
                }
            })
        });

        let final_state = state;
        let flush_stream = once(async move {
            let mut guard = final_state.lock();
            let (buffer, last_ts) = &mut *guard;

            if !buffer.is_empty() {
                let window = take(buffer);
                let ts = last_ts
                    .take()
                    .expect("timestamp must exist for partial window");
                Some(StreamItem::Value(Out::with_timestamp(window, ts.into())))
            } else {
                None
            }
        })
        .filter_map(ready);

        Box::pin(main_stream.chain(flush_stream))
    }
}

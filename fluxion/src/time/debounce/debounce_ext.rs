// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::runtime::Runtime;
use crate::time::debounce::debounce_stream::DebounceStream;
use crate::time::default_runtime::DefaultRuntime;
#[cfg(not(feature = "std"))]
#[allow(unused_imports)]
use alloc::boxed::Box;
use core::fmt::Debug;
use core::time::Duration;
use fluxion_core::fluxion::Fluxion;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use futures::Stream;

/// The [`debounce`](DebounceExt::debounce) operator.
pub trait DebounceExt<T, R>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + 'static,
    R: Runtime,
{
    /// Emits the latest value once no new value has arrived for `duration`.
    ///
    /// The stream holds one value. Each value received replaces the one held,
    /// which is dropped, and restarts the timer; when the timer fires, the held
    /// value is emitted. The timer starts when the operator receives the value,
    /// on the runtime's clock: the items' timestamps are not read. When the
    /// source ends, the held value is emitted at once, without waiting, and the
    /// stream ends.
    ///
    /// # Errors
    ///
    /// An error is emitted at once. It drops the held value and stops the timer;
    /// the stream goes on.
    ///
    /// # Timestamps
    ///
    /// A value leaves with its own timestamp. The items' timestamp must be the
    /// runtime's instant, `<DefaultRuntime as Runtime>::Instant`, as in
    /// [`InstantTimestamped`](crate::time::instant_timestamped::InstantTimestamped).
    ///
    /// # Runtimes
    ///
    /// Every runtime; the timer is [`DefaultRuntime`]'s.
    ///
    /// # Example
    ///
    /// ```
    /// use fluxion_core::stream_item::StreamItem;
    /// use fluxion_core::timestamped::Timestamped;
    /// use fluxion_rx::runtime::impls::tokio::tokio_timer::TokioTimer;
    /// use fluxion_rx::runtime::timer::Timer;
    /// use fluxion_rx::stream::into_fluxion_stream::into_fluxion_stream::IntoFluxionStream;
    /// use fluxion_rx::time::debounce::debounce_ext::DebounceExt;
    /// use fluxion_rx::time::tokio_timestamped::TokioTimestamped;
    /// use futures::{poll, StreamExt};
    /// use std::time::Duration;
    /// use tokio::time::sleep;
    ///
    /// # #[tokio::main(flavor = "current_thread", start_paused = true)]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let (tx, rx) = async_channel::unbounded();
    /// let mut debounced = rx.into_fluxion_stream().debounce(Duration::from_millis(100));
    ///
    /// tx.try_send(TokioTimestamped::new(1, TokioTimer.now()))?;
    /// assert!(poll!(debounced.next()).is_pending());
    /// sleep(Duration::from_millis(60)).await;
    /// tx.try_send(TokioTimestamped::new(2, TokioTimer.now()))?;
    /// assert!(poll!(debounced.next()).is_pending());
    /// sleep(Duration::from_millis(60)).await;
    /// assert!(poll!(debounced.next()).is_pending());
    ///
    /// let quiet = debounced.next().await;
    /// assert_eq!(quiet.and_then(StreamItem::ok).map(Timestamped::into_inner), Some(2));
    ///
    /// tx.try_send(TokioTimestamped::new(3, TokioTimer.now()))?;
    /// drop(tx);
    /// let last = debounced.next().await;
    /// assert_eq!(last.and_then(StreamItem::ok).map(Timestamped::into_inner), Some(3));
    /// assert!(debounced.next().await.is_none());
    /// # Ok(())
    /// # }
    /// ```
    fn debounce(
        self,
        duration: Duration,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync;
}

impl<S, T> DebounceExt<T, DefaultRuntime> for S
where
    S: Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync,
    T: Fluxion<Timestamp = <DefaultRuntime as Runtime>::Instant> + MaybeSend + MaybeSync,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
{
    fn debounce(
        self,
        duration: Duration,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync {
        Box::pin(DebounceStream::<S, T, DefaultRuntime>::new(self, duration))
    }
}

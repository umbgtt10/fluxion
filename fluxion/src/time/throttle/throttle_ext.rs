// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::runtime::Runtime;
use crate::time::default_runtime::DefaultRuntime;
use crate::time::throttle::throttle_stream::ThrottleStream;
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

/// The [`throttle`](ThrottleExt::throttle) operator.
pub trait ThrottleExt<T, R>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + 'static,
    R: Runtime,
{
    /// Emits a value at once, then drops the values that arrive in the next `duration`.
    ///
    /// A value received outside a window is emitted at once and opens a window
    /// of `duration`. Values received inside the window are dropped, not held:
    /// nothing is emitted when it closes, and the first value after it opens
    /// the next one. The window starts when the operator receives the value,
    /// on the runtime's clock: the items' timestamps are not read. The stream
    /// ends when the source ends.
    ///
    /// # Errors
    ///
    /// An error is emitted at once, inside a window or not, and neither opens
    /// nor closes one. The stream goes on.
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
    /// use fluxion_rx::time::throttle::throttle_ext::ThrottleExt;
    /// use fluxion_rx::time::tokio_timestamped::TokioTimestamped;
    /// use futures::{poll, StreamExt};
    /// use std::time::Duration;
    /// use tokio::time::sleep;
    ///
    /// # #[tokio::main(flavor = "current_thread", start_paused = true)]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let (tx, rx) = async_channel::unbounded();
    /// let mut throttled = rx.into_fluxion_stream().throttle(Duration::from_millis(100));
    ///
    /// tx.try_send(TokioTimestamped::new(1, TokioTimer.now()))?;
    /// tx.try_send(TokioTimestamped::new(2, TokioTimer.now()))?;
    /// let first = throttled.next().await;
    /// assert_eq!(first.and_then(StreamItem::ok).map(Timestamped::into_inner), Some(1));
    /// assert!(poll!(throttled.next()).is_pending());
    ///
    /// sleep(Duration::from_millis(100)).await;
    /// tx.try_send(TokioTimestamped::new(3, TokioTimer.now()))?;
    /// drop(tx);
    /// let next = throttled.next().await;
    /// assert_eq!(next.and_then(StreamItem::ok).map(Timestamped::into_inner), Some(3));
    /// assert!(throttled.next().await.is_none());
    /// # Ok(())
    /// # }
    /// ```
    fn throttle(
        self,
        duration: Duration,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync;
}

impl<S, T> ThrottleExt<T, DefaultRuntime> for S
where
    S: Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync,
    T: Fluxion<Timestamp = <DefaultRuntime as Runtime>::Instant> + MaybeSend + MaybeSync,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
{
    fn throttle(
        self,
        duration: Duration,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync {
        Box::pin(ThrottleStream::<S, T, DefaultRuntime>::new(self, duration))
    }
}

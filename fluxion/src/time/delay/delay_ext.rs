// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::runtime::Runtime;
use crate::time::default_runtime::DefaultRuntime;
use crate::time::delay::delay_stream::DelayStream;
use core::fmt::Debug;
use core::time::Duration;
use fluxion_core::fluxion::Fluxion;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use futures::Stream;

/// The [`delay`](DelayExt::delay) operator.
pub trait DelayExt<T, R>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + 'static,
    R: Runtime,
{
    /// Emits each value `duration` after the operator received it.
    ///
    /// Each value gets its own timer, started when the operator receives it, on
    /// the runtime's clock: the items' timestamps are not read. Values leave in
    /// the order they arrived, and the stream holds every value in flight. When
    /// the source ends, the values still in flight are emitted, each at its
    /// time, and then the stream ends. The stream is not boxed: it is `Unpin`
    /// when the source is.
    ///
    /// # Errors
    ///
    /// An error is emitted at once, ahead of the values still in flight, which
    /// it does not cancel. The stream goes on.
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
    /// use fluxion_rx::time::delay::delay_ext::DelayExt;
    /// use fluxion_rx::time::tokio_timestamped::TokioTimestamped;
    /// use futures::{poll, StreamExt};
    /// use std::time::Duration;
    /// use tokio::time::sleep;
    ///
    /// # #[tokio::main(flavor = "current_thread", start_paused = true)]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let (tx, rx) = async_channel::unbounded();
    /// let mut delayed = rx.into_fluxion_stream().delay(Duration::from_millis(100));
    ///
    /// tx.try_send(TokioTimestamped::new(1, TokioTimer.now()))?;
    /// assert!(poll!(delayed.next()).is_pending());
    /// sleep(Duration::from_millis(40)).await;
    /// tx.try_send(TokioTimestamped::new(2, TokioTimer.now()))?;
    /// drop(tx);
    /// assert!(poll!(delayed.next()).is_pending());
    ///
    /// let first = delayed.next().await;
    /// assert_eq!(first.and_then(StreamItem::ok).map(Timestamped::into_inner), Some(1));
    /// let second = delayed.next().await;
    /// assert_eq!(second.and_then(StreamItem::ok).map(Timestamped::into_inner), Some(2));
    /// assert!(delayed.next().await.is_none());
    /// # Ok(())
    /// # }
    /// ```
    fn delay(self, duration: Duration)
        -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync;
}

impl<S, T> DelayExt<T, DefaultRuntime> for S
where
    S: Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync,
    T: Fluxion<Timestamp = <DefaultRuntime as Runtime>::Instant> + MaybeSend + MaybeSync,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
{
    fn delay(
        self,
        duration: Duration,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync {
        DelayStream::<S, T, DefaultRuntime>::new(self, duration)
    }
}

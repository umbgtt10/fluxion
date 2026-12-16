// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::runtime::Runtime;
use crate::time::default_runtime::DefaultRuntime;
use crate::time::sample::sample_stream::SampleStream;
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

/// The [`sample`](SampleExt::sample) operator.
pub trait SampleExt<T, R>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + 'static,
    R: Runtime,
{
    /// Emits, at the end of each period of `duration`, the latest value received in it.
    ///
    /// The stream holds one value; each value received replaces it. The first
    /// period starts when `sample` is called, so under tokio the call must run
    /// inside the runtime. At the end of a period the held value is emitted and
    /// a new period starts; a period with no value emits nothing, and the stream
    /// is then not woken at the end of the next one: the first value received
    /// after that end is emitted as soon as it arrives. The timer runs on the
    /// runtime's clock; the items' timestamps are not read. The operator takes
    /// every item the source has ready before it checks the timer. When the
    /// source ends, the stream ends at once and the held value is dropped.
    ///
    /// # Errors
    ///
    /// An error is emitted at once; the held value stays held. The stream goes on.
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
    /// use fluxion_rx::time::sample::sample_ext::SampleExt;
    /// use fluxion_rx::time::tokio_timestamped::TokioTimestamped;
    /// use futures::{poll, StreamExt};
    /// use std::time::Duration;
    ///
    /// # #[tokio::main(flavor = "current_thread", start_paused = true)]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let (tx, rx) = async_channel::unbounded();
    /// let mut sampled = rx.into_fluxion_stream().sample(Duration::from_millis(100));
    ///
    /// tx.try_send(TokioTimestamped::new(1, TokioTimer.now()))?;
    /// tx.try_send(TokioTimestamped::new(2, TokioTimer.now()))?;
    /// assert!(poll!(sampled.next()).is_pending());
    /// let tick = sampled.next().await;
    /// assert_eq!(tick.and_then(StreamItem::ok).map(Timestamped::into_inner), Some(2));
    ///
    /// tx.try_send(TokioTimestamped::new(3, TokioTimer.now()))?;
    /// drop(tx);
    /// assert!(sampled.next().await.is_none());
    /// # Ok(())
    /// # }
    /// ```
    fn sample(
        self,
        duration: Duration,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync;
}

impl<S, T> SampleExt<T, DefaultRuntime> for S
where
    S: Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync,
    T: Fluxion<Timestamp = <DefaultRuntime as Runtime>::Instant> + MaybeSend + MaybeSync,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
{
    fn sample(
        self,
        duration: Duration,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync {
        Box::pin(SampleStream::<S, T, DefaultRuntime>::new(self, duration))
    }
}

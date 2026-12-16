// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::runtime::Runtime;
use crate::time::default_runtime::DefaultRuntime;
use crate::time::timeout::timeout_stream::TimeoutStream;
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

/// The [`timeout`](TimeoutExt::timeout) operator.
pub trait TimeoutExt<T, R>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + 'static,
    R: Runtime,
{
    /// Emits the source's items as they come, and a timeout error, then ends, if
    /// no item arrives within `duration`.
    ///
    /// The timer starts when `timeout` is called, not at the first poll, so under
    /// tokio the call must run inside the runtime. Each item received -- a value
    /// or an error -- is emitted at once and restarts the timer. If the timer
    /// fires first, the stream emits its error and ends; the source is not polled
    /// again. When the source ends first, the stream ends with no error. The
    /// timer runs on the runtime's clock; the items' timestamps are not read.
    ///
    /// # Errors
    ///
    /// The stream's own error is
    /// [`FluxionError::TimeoutError`](fluxion_core::fluxion_error::FluxionError::TimeoutError),
    /// with the context `"Timeout"`, and it is the last item. An error from the
    /// source passes through and the stream goes on.
    ///
    /// # Timestamps
    ///
    /// An item leaves with its own timestamp; the timeout error, like every
    /// error, has none. The items' timestamp must be the runtime's instant,
    /// `<DefaultRuntime as Runtime>::Instant`, as in
    /// [`InstantTimestamped`](crate::time::instant_timestamped::InstantTimestamped).
    ///
    /// # Runtimes
    ///
    /// Every runtime; the timer is [`DefaultRuntime`]'s.
    ///
    /// # Example
    ///
    /// ```
    /// use fluxion_core::fluxion_error::FluxionError;
    /// use fluxion_core::stream_item::StreamItem;
    /// use fluxion_core::timestamped::Timestamped;
    /// use fluxion_rx::runtime::impls::tokio::tokio_timer::TokioTimer;
    /// use fluxion_rx::runtime::timer::Timer;
    /// use fluxion_rx::stream::into_fluxion_stream::into_fluxion_stream::IntoFluxionStream;
    /// use fluxion_rx::time::timeout::timeout_ext::TimeoutExt;
    /// use fluxion_rx::time::tokio_timestamped::TokioTimestamped;
    /// use futures::StreamExt;
    /// use std::time::Duration;
    ///
    /// # #[tokio::main(flavor = "current_thread", start_paused = true)]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let (tx, rx) = async_channel::unbounded();
    /// let mut guarded = rx.into_fluxion_stream().timeout(Duration::from_millis(100));
    ///
    /// tx.try_send(TokioTimestamped::new(1, TokioTimer.now()))?;
    /// let first = guarded.next().await;
    /// assert_eq!(first.and_then(StreamItem::ok).map(Timestamped::into_inner), Some(1));
    ///
    /// let silence = guarded.next().await;
    /// assert!(matches!(
    ///     silence,
    ///     Some(StreamItem::Error(FluxionError::TimeoutError { .. }))
    /// ));
    /// assert!(guarded.next().await.is_none());
    /// assert!(!tx.is_closed());
    /// # Ok(())
    /// # }
    /// ```
    fn timeout(
        self,
        duration: Duration,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync;
}

impl<S, T> TimeoutExt<T, DefaultRuntime> for S
where
    S: Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync,
    T: Fluxion<Timestamp = <DefaultRuntime as Runtime>::Instant> + MaybeSend + MaybeSync,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
{
    fn timeout(
        self,
        duration: Duration,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync {
        Box::pin(TimeoutStream::<S, T, DefaultRuntime>::new(self, duration))
    }
}

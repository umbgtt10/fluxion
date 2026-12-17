// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::stream::share::fluxion_shared::FluxionShared;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use futures::Stream;

/// The [`share`](ShareExt::share) operator, on every stream of [`StreamItem`]s.
pub trait ShareExt<T: Clone + MaybeSend + MaybeSync + 'static>:
    Stream<Item = StreamItem<T>>
{
    /// Reads the stream once and hands each item to every subscriber of the [`FluxionShared`] it
    /// returns.
    ///
    /// The call spawns a task on the selected runtime
    /// ([`FluxionTask`](crate::runtime::fluxion_task::FluxionTask)); under Tokio it must be made
    /// inside a runtime. The task starts reading the source at the first subscription, then
    /// sends each item to the subscribers of the moment: a later subscriber receives only what is
    /// read after it subscribed, and an item read while nobody is subscribed is lost. Each subscriber
    /// has its own unbounded buffer and its own clone of each item. When the source ends, every
    /// subscriber ends after the items it holds, and subscribing fails with
    /// `SubjectError::Closed`. Dropping the `FluxionShared` closes it the same way and cancels the
    /// task.
    ///
    /// # Errors
    ///
    /// The first `Error` item is sent to every subscriber, and the shared stream then closes:
    /// every subscriber ends, and the source is not read further.
    ///
    /// # Timestamps
    ///
    /// Items are passed on as they came; `T` need only be `Clone`.
    ///
    /// # Runtimes
    ///
    /// Compiled with `runtime-tokio`, `runtime-smol` or `runtime-async-std`, or on a `wasm32`
    /// target; absent under `runtime-embassy` alone, where a library cannot spawn.
    ///
    /// # Example
    ///
    /// ```
    /// use fluxion_core::fluxion_error::FluxionError;
    /// use fluxion_core::stream_item::StreamItem;
    /// use fluxion_rx::stream::share::share_ext::ShareExt;
    /// use fluxion_test_utils::helpers::test_channel_with_errors;
    /// use fluxion_test_utils::sequenced::Sequenced;
    /// use futures::StreamExt;
    ///
    /// # use anyhow::Result;
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() -> Result<()> {
    /// let (tx, source) = test_channel_with_errors::<Sequenced<i32>>();
    /// let shared = source.share();
    /// let first = shared.subscribe()?;
    /// let second = shared.subscribe()?;
    ///
    /// tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 1)))?;
    /// tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("disconnected")))?;
    /// tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(2, 3)))?;
    ///
    /// for subscriber in [first, second] {
    ///     let items: Vec<_> = subscriber.collect().await;
    ///     assert_eq!(items.len(), 2);
    ///     assert_eq!(items[0], StreamItem::Value(Sequenced::with_timestamp(1, 1)));
    ///     assert!(items[1].is_error());
    /// }
    /// assert!(shared.is_closed());
    /// # Ok(())
    /// # }
    /// ```
    fn share(self) -> FluxionShared<T>
    where
        Self: Unpin + MaybeSend + MaybeSync + 'static;
}

impl<S, T> ShareExt<T> for S
where
    S: Stream<Item = StreamItem<T>>,
    T: Clone + MaybeSend + MaybeSync + 'static,
{
    fn share(self) -> FluxionShared<T>
    where
        Self: Unpin + MaybeSend + MaybeSync + 'static,
    {
        FluxionShared::new(self)
    }
}

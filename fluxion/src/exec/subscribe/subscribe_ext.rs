// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use alloc::boxed::Box;
use async_trait::async_trait;
use core::fmt::Debug;
use core::future::Future;
use core::result::Result as CoreResult;
use fluxion_core::cancellation_token::CancellationToken;
use fluxion_core::fluxion_error::Result;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_sync::MaybeSync;
use futures::stream::{Stream, StreamExt};

/// The [`subscribe`](SubscribeExt::subscribe) operator.
#[cfg_attr(
    any(
        all(feature = "runtime-tokio", not(target_arch = "wasm32")),
        feature = "runtime-smol",
        feature = "runtime-async-std"
    ),
    async_trait
)]
#[cfg_attr(not(any(
    all(feature = "runtime-tokio", not(target_arch = "wasm32")),
    feature = "runtime-smol",
    feature = "runtime-async-std"
)), async_trait(?Send))]
pub trait SubscribeExt<T>: Stream<Item = T> + Sized {
    /// Runs `on_next_func` on every item of the stream, one at a time, and
    /// resolves when the stream ends.
    ///
    /// Each item's handler is awaited before the next item is pulled, inline in
    /// the task that awaits `subscribe`: nothing is spawned. Items reach the
    /// handler as the stream yields them, a fluxion stream's `StreamItem::Error`
    /// included. The stream must be `Unpin`; `Box::pin` one that is not.
    ///
    /// The handler gets `cancellation_token`, or a new token if `None`;
    /// `subscribe` never cancels it. It checks the token as each item arrives:
    /// once it is cancelled, it drops that item and returns. A cancellation
    /// interrupts neither a handler in flight nor the wait for the next item.
    ///
    /// # Errors
    ///
    /// An `Err` from `on_next_func` goes to the required `on_error_callback`,
    /// and the next item is processed. `subscribe` always resolves to `Ok(())`.
    ///
    /// # Timestamps
    ///
    /// None are read or set.
    ///
    /// # Runtimes
    ///
    /// Every runtime. The future is `Send` with `runtime-tokio` (not on
    /// `wasm32`), `runtime-smol` or `runtime-async-std`.
    ///
    /// # Example
    ///
    /// ```
    /// use fluxion_core::cancellation_token::CancellationToken;
    /// use fluxion_rx::exec::subscribe::subscribe_ext::SubscribeExt;
    /// use futures::lock::Mutex;
    /// use futures::stream::iter;
    /// use std::sync::atomic::{AtomicUsize, Ordering};
    /// use std::sync::Arc;
    ///
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() {
    /// let handled = Arc::new(Mutex::new(Vec::new()));
    /// let failures = Arc::new(AtomicUsize::new(0));
    /// let (sink, counter) = (handled.clone(), failures.clone());
    /// let on_next = move |value: i32, _token: CancellationToken| {
    ///     let sink = sink.clone();
    ///     async move {
    ///         if value % 2 == 0 {
    ///             return Err(format!("{value} is even"));
    ///         }
    ///         sink.lock().await.push(value);
    ///         Ok(())
    ///     }
    /// };
    /// let on_error = move |_error: String| {
    ///     counter.fetch_add(1, Ordering::SeqCst);
    /// };
    ///
    /// let result = iter([1, 2, 3, 4, 5]).subscribe(on_next, on_error, None).await;
    ///
    /// assert!(result.is_ok());
    /// assert_eq!(*handled.lock().await, [1, 3, 5]);
    /// assert_eq!(failures.load(Ordering::SeqCst), 2);
    /// # }
    /// ```
    async fn subscribe<F, Fut, E, OnError>(
        self,
        on_next_func: F,
        on_error_callback: OnError,
        cancellation_token: Option<CancellationToken>,
    ) -> Result<()>
    where
        F: Fn(T, CancellationToken) -> Fut + Clone + MaybeSend + MaybeSync + 'static,
        Fut: Future<Output = CoreResult<(), E>> + MaybeSend + MaybeSync + 'static,
        OnError: Fn(E) + Clone + MaybeSend + MaybeSync + 'static,
        T: Debug + Clone + MaybeSend + MaybeSync + 'static,
        E: MaybeSend + MaybeSync + 'static;
}

#[cfg_attr(
    any(
        all(feature = "runtime-tokio", not(target_arch = "wasm32")),
        feature = "runtime-smol",
        feature = "runtime-async-std"
    ),
    async_trait
)]
#[cfg_attr(not(any(
    all(feature = "runtime-tokio", not(target_arch = "wasm32")),
    feature = "runtime-smol",
    feature = "runtime-async-std"
)), async_trait(?Send))]
impl<S, T> SubscribeExt<T> for S
where
    S: Stream<Item = T> + Unpin + MaybeSend + MaybeSync + 'static,
    T: MaybeSend + MaybeSync + 'static,
{
    async fn subscribe<F, Fut, E, OnError>(
        self,
        on_next_func: F,
        on_error_callback: OnError,
        cancellation_token: Option<CancellationToken>,
    ) -> Result<()>
    where
        F: Fn(T, CancellationToken) -> Fut + Clone + MaybeSend + MaybeSync + 'static,
        Fut: Future<Output = CoreResult<(), E>> + MaybeSend + MaybeSync + 'static,
        OnError: Fn(E) + Clone + MaybeSend + MaybeSync + 'static,
        T: Debug + Clone + MaybeSend + MaybeSync + 'static,
        E: MaybeSend + MaybeSync + 'static,
    {
        let mut stream = self;
        let cancellation_token = cancellation_token.unwrap_or_default();

        while let Some(item) = stream.next().await {
            if cancellation_token.is_cancelled() {
                break;
            }

            let result = on_next_func(item.clone(), cancellation_token.clone()).await;

            if let Err(error) = result {
                on_error_callback(error);
            }
        }

        Ok(())
    }
}

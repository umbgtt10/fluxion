// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::exec::subscribe_latest::subscribe_latest_context::SubscribeLatestContext;
use crate::runtime::fluxion_task::FluxionTask;
use alloc::sync::Arc;
use async_trait::async_trait;
use core::fmt::Debug;
use core::future::Future;
use core::result::Result as CoreResult;
use fluxion_core::cancellation_token::CancellationToken;
use fluxion_core::fluxion_error::Result;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_sync::MaybeSync;
use futures::{Stream, StreamExt};

/// The [`subscribe_latest`](SubscribeLatestExt::subscribe_latest) operator.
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
pub trait SubscribeLatestExt<T>: Stream<Item = T> + Sized {
    /// Runs `on_next_func` on the latest item: items that arrive while a handler
    /// runs replace one another, and the last of them is handled next.
    ///
    /// An item that finds no handler running starts a task, spawned with
    /// [`FluxionTask`], that runs the handler on it, then on the item waiting,
    /// if any. A handler in flight is never cancelled, and at most one runs at
    /// a time. `subscribe_latest` pulls the whole stream, then waits for the
    /// handler in flight and the item waiting. The stream must be `Unpin`.
    ///
    /// The handler gets `cancellation_token`, or a new token if `None`;
    /// `subscribe_latest` never cancels it. Once it is cancelled, new items are
    /// dropped and the item waiting is not handled, but the stream is still
    /// pulled to its end, and the returned future resolves once the handler in
    /// flight has finished.
    ///
    /// # Errors
    ///
    /// An `Err` from `on_next_func` goes to the required `on_error_callback`,
    /// and the task goes on. `subscribe_latest` always resolves to `Ok(())`.
    ///
    /// # Timestamps
    ///
    /// None are read or set.
    ///
    /// # Runtimes
    ///
    /// Compiled with `runtime-tokio`, `runtime-smol` or `runtime-async-std`, or
    /// on `wasm32`: not under Embassy alone, where a library cannot spawn.
    ///
    /// # Example
    ///
    /// ```
    /// use fluxion_core::cancellation_token::CancellationToken;
    /// use fluxion_rx::exec::subscribe_latest::subscribe_latest_ext::SubscribeLatestExt;
    /// use futures::lock::Mutex;
    /// use std::sync::Arc;
    /// use std::time::Duration;
    /// use tokio::time::sleep;
    ///
    /// # #[tokio::main(flavor = "current_thread", start_paused = true)]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let (tx, rx) = async_channel::unbounded::<i32>();
    /// let handled = Arc::new(Mutex::new(Vec::new()));
    /// let sink = handled.clone();
    /// let on_next = move |value: i32, _token: CancellationToken| {
    ///     let sink = sink.clone();
    ///     async move {
    ///         sleep(Duration::from_millis(100)).await;
    ///         sink.lock().await.push(value);
    ///         Ok::<(), String>(())
    ///     }
    /// };
    /// let subscription =
    ///     tokio::spawn(Box::pin(rx).subscribe_latest(on_next, |_: String| {}, None));
    ///
    /// tx.try_send(1)?;
    /// sleep(Duration::from_millis(10)).await;
    /// tx.try_send(2)?;
    /// tx.try_send(3)?;
    /// drop(tx);
    ///
    /// subscription.await??;
    /// assert_eq!(*handled.lock().await, [1, 3]);
    /// # Ok(())
    /// # }
    /// ```
    async fn subscribe_latest<F, Fut, E, OnError>(
        self,
        on_next_func: F,
        on_error_callback: OnError,
        cancellation_token: Option<CancellationToken>,
    ) -> Result<()>
    where
        F: Fn(T, CancellationToken) -> Fut + Clone + MaybeSend + MaybeSync + 'static,
        Fut: Future<Output = CoreResult<(), E>> + MaybeSend + MaybeSync + 'static,
        OnError: Fn(E) + Clone + MaybeSend + MaybeSync + 'static,
        E: MaybeSend + MaybeSync + 'static,
        T: Debug + Clone + MaybeSend + MaybeSync + 'static;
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
impl<S, T> SubscribeLatestExt<T> for S
where
    S: Stream<Item = T> + Unpin + MaybeSend + MaybeSync + 'static,
    T: Debug + Clone + MaybeSend + MaybeSync + 'static,
{
    async fn subscribe_latest<F, Fut, E, OnError>(
        self,
        on_next_func: F,
        on_error_callback: OnError,
        cancellation_token: Option<CancellationToken>,
    ) -> Result<()>
    where
        F: Fn(T, CancellationToken) -> Fut + Clone + MaybeSend + MaybeSync + 'static,
        Fut: Future<Output = CoreResult<(), E>> + MaybeSend + MaybeSync + 'static,
        OnError: Fn(E) + Clone + MaybeSend + MaybeSync + 'static,
        E: MaybeSend + MaybeSync + 'static,
        T: Debug + Clone + MaybeSend + MaybeSync + 'static,
    {
        let state = Arc::new(SubscribeLatestContext::default());
        let cancellation_token = cancellation_token.unwrap_or_default();
        let state_for_wait = state.clone();

        self.for_each(move |new_data| {
            let on_next_func = on_next_func.clone();
            let state = state.clone();
            let cancellation_token = cancellation_token.clone();
            let on_error_callback = on_error_callback.clone();
            async move {
                if cancellation_token.is_cancelled() {
                    return;
                }

                if state.enqueue_and_try_start_processing(new_data).await {
                    let state_for_task = state.clone();
                    let on_next_func = on_next_func.clone();
                    let on_error_callback = on_error_callback.clone();
                    let cancellation_token = cancellation_token.clone();

                    let task = FluxionTask::spawn(|task_cancel| async move {
                        while let Some(item) = state_for_task.get_item().await {
                            if task_cancel.is_cancelled() || cancellation_token.is_cancelled() {
                                state_for_task.abandon_processing().await;
                                break;
                            }

                            if let Err(error) =
                                on_next_func(item.clone(), cancellation_token.clone()).await
                            {
                                on_error_callback(error);
                            }

                            if !state_for_task.finish_processing_and_check_for_next().await {
                                break;
                            }
                        }

                        state_for_task.notify_task_complete();
                    });

                    state.set_task(task).await;
                }
            }
        })
        .await;

        state_for_wait.wait_for_processing_complete().await;

        Ok(())
    }
}

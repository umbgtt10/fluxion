// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

//! Spawns a task on the enabled runtime and cancels its token on drop.
//! See [`FluxionTask`].

#[cfg(all(
    feature = "runtime-async-std",
    not(target_arch = "wasm32"),
    not(feature = "runtime-tokio"),
    not(feature = "runtime-smol")
))]
use async_std::task::spawn;
use core::future::Future;
use fluxion_core::cancellation_token::CancellationToken;
#[cfg(all(
    feature = "runtime-smol",
    not(target_arch = "wasm32"),
    not(feature = "runtime-tokio")
))]
use smol::spawn;
#[cfg(all(feature = "runtime-tokio", not(target_arch = "wasm32")))]
use tokio::spawn;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen_futures::spawn_local;

/// A spawned task's handle: it cancels the task's [`CancellationToken`] when
/// dropped.
///
/// [`spawn`](Self::spawn) gives the task a token and detaches it. Cancelling
/// -- by [`cancel`](Self::cancel) or by dropping the handle -- only cancels the
/// token: the task is never aborted, and stops only if it watches the token.
/// The handle cannot join the task or tell whether it has ended.
///
/// The task is spawned with `tokio::spawn`, `smol::spawn` or
/// `async_std::task::spawn`, the first of those runtimes enabled, and on
/// `wasm32` with `wasm_bindgen_futures::spawn_local` whatever the features.
/// Under Embassy alone it is absent: a library cannot spawn there.
///
/// # Example
///
/// ```
/// use fluxion_rx::runtime::fluxion_task::FluxionTask;
///
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() {
/// let (stopped_tx, stopped_rx) = async_channel::bounded::<()>(1);
/// let task = FluxionTask::spawn(|cancel| async move {
///     cancel.cancelled().await;
///     drop(stopped_tx);
/// });
///
/// assert!(!task.is_cancelled());
/// drop(task);
/// assert!(stopped_rx.recv().await.is_err());
/// # }
/// ```
#[derive(Debug)]
pub struct FluxionTask {
    cancel: CancellationToken,
}

impl FluxionTask {
    /// Calls `f` with a new token, at once, and spawns the future it returns.
    ///
    /// Under tokio it must be called inside the runtime, as `tokio::spawn` is.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn spawn<F, Fut>(f: F) -> Self
    where
        F: FnOnce(CancellationToken) -> Fut + Send + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        let cancel = CancellationToken::new();
        let cancel_clone = cancel.clone();
        let _future = f(cancel_clone);

        #[cfg(feature = "runtime-tokio")]
        spawn(_future);

        #[cfg(all(feature = "runtime-smol", not(feature = "runtime-tokio")))]
        spawn(_future).detach();

        #[cfg(all(
            feature = "runtime-async-std",
            not(target_arch = "wasm32"),
            not(feature = "runtime-tokio"),
            not(feature = "runtime-smol")
        ))]
        spawn(_future);

        Self { cancel }
    }

    /// Calls `f` with a new token, at once, and spawns the future it returns
    /// with `wasm_bindgen_futures::spawn_local`; neither needs to be `Send`.
    #[cfg(target_arch = "wasm32")]
    pub fn spawn<F, Fut>(f: F) -> Self
    where
        F: FnOnce(CancellationToken) -> Fut + 'static,
        Fut: Future<Output = ()> + 'static,
    {
        let cancel = CancellationToken::new();
        let cancel_clone = cancel.clone();
        let _future = f(cancel_clone);

        spawn_local(_future);

        Self { cancel }
    }

    /// Cancels the task's token, as dropping the handle does.
    pub fn cancel(&self) {
        self.cancel.cancel();
    }

    /// Whether the task's token has been cancelled; it says nothing about
    /// whether the task has ended.
    pub fn is_cancelled(&self) -> bool {
        self.cancel.is_cancelled()
    }
}

impl Drop for FluxionTask {
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}

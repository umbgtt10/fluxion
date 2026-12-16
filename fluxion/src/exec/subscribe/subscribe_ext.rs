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
    /// Subscribes to the stream with an async handler, processing items sequentially.
    ///
    /// This method consumes the stream and processes each item with the provided handler.
    /// Items are processed in the order they arrive, with each item's handler completing
    /// before the next item is processed.
    ///
    /// # Behavior
    ///
    /// - Processes each stream item with the provided async handler sequentially
    /// - Waits for handler completion before processing next item
    /// - Continues until stream ends or cancellation token is triggered
    /// - Errors from handlers are passed to the error callback
    ///
    /// # Arguments
    ///
    /// * `on_next_func` - Async function called for each stream item
    /// * `on_error_callback` - Error handler called when handler returns an error
    /// * `cancellation_token` - Optional token to stop processing
    ///
    /// # See Also
    ///
    /// - `SubscribeLatestExt::subscribe_latest` - Cancels old work for new items, under the runtimes that spawn tasks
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

// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use futures::future::ready;
use futures::{Stream, StreamExt};

/// The [`on_error`](OnErrorExt::on_error) operator, on every stream of [`StreamItem`]s.
pub trait OnErrorExt<T>: Stream<Item = StreamItem<T>> + Sized {
    /// Emits every value, and the errors `handler` does not consume.
    ///
    /// `handler` receives each error as `&FluxionError`, when the stream is polled for it.
    /// Returning `true` consumes the error: it is not emitted. Returning `false` passes it on.
    /// Values pass through without calling `handler`. In a chain of `on_error` calls, each sees
    /// only the errors the ones before it passed on. Nothing is buffered or reordered, and the
    /// stream ends when the source ends -- never because of an error.
    ///
    /// # Errors
    ///
    /// This operator is where errors are handled: an `Error` item is consumed or passed on as
    /// `handler` decides, and the stream continues either way.
    ///
    /// # Timestamps
    ///
    /// Values are passed on as they came; `T` need not be timestamped.
    ///
    /// # Runtimes
    ///
    /// Every runtime.
    ///
    /// # Example
    ///
    /// ```
    /// use fluxion_core::fluxion_error::FluxionError;
    /// use fluxion_core::stream_item::StreamItem;
    /// use fluxion_rx::stream::on_error::on_error_ext::OnErrorExt;
    /// use fluxion_test_utils::helpers::test_channel_with_errors;
    /// use fluxion_test_utils::sequenced::Sequenced;
    /// use futures::StreamExt;
    ///
    /// # use anyhow::Result;
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() -> Result<()> {
    /// let (tx, source) = test_channel_with_errors::<Sequenced<i32>>();
    /// let handled = source.on_error(|error: &FluxionError| {
    ///     matches!(error, FluxionError::StreamProcessingError { context } if context == "retry")
    /// });
    ///
    /// tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 1)))?;
    /// tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("retry")))?;
    /// tx.unbounded_send(StreamItem::Error(FluxionError::timeout_error("no reply")))?;
    /// tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(2, 4)))?;
    /// drop(tx);
    ///
    /// let items: Vec<_> = handled.collect().await;
    /// assert_eq!(items.len(), 3);
    /// assert_eq!(items[0], StreamItem::Value(Sequenced::with_timestamp(1, 1)));
    /// assert!(matches!(&items[1], StreamItem::Error(FluxionError::TimeoutError { .. })));
    /// assert_eq!(items[2], StreamItem::Value(Sequenced::with_timestamp(2, 4)));
    /// # Ok(())
    /// # }
    /// ```
    fn on_error<F>(self, handler: F) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync
    where
        F: FnMut(&FluxionError) -> bool + MaybeSend + MaybeSync + 'static,
        Self: MaybeSend + MaybeSync + 'static;
}

impl<S, T> OnErrorExt<T> for S
where
    S: Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync + 'static,
    T: MaybeSend + MaybeSync + 'static,
{
    fn on_error<F>(
        self,
        mut handler: F,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync
    where
        F: FnMut(&FluxionError) -> bool + MaybeSend + MaybeSync + 'static,
    {
        self.filter_map(move |item| {
            ready(match item {
                StreamItem::Error(err) => {
                    if handler(&err) {
                        None
                    } else {
                        Some(StreamItem::Error(err))
                    }
                }
                other => Some(other),
            })
        })
    }
}

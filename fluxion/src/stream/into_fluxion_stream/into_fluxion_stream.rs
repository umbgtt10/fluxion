// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use alloc::boxed::Box;
use async_channel::Receiver;
use core::fmt::Debug;
use core::pin::Pin;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_send_stream::MaybeSendStream;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use fluxion_core::timestamped::Timestamped;
use futures::{Stream, StreamExt};

/// Turns a channel's receiver into a stream of [`StreamItem`]s; implemented for
/// `async_channel::Receiver` only.
pub trait IntoFluxionStream<T> {
    /// Emits each message the receiver takes, as a `StreamItem::Value`.
    ///
    /// Messages come out in the order the channel delivers them, as the stream is polled; nothing
    /// is buffered beyond the channel. The stream ends when every sender has been dropped and the
    /// channel is empty. A clone of the receiver competes for the same messages: each message
    /// reaches one receiver only.
    ///
    /// # Errors
    ///
    /// Never emits an `Error` item.
    ///
    /// # Timestamps
    ///
    /// The messages are emitted as they were sent: `T` must already carry its timestamp for the
    /// operators that need one, as `Sequenced` does.
    ///
    /// # Runtimes
    ///
    /// Every runtime.
    ///
    /// # Example
    ///
    /// ```
    /// use async_channel::unbounded;
    /// use fluxion_core::stream_item::StreamItem;
    /// use fluxion_rx::stream::into_fluxion_stream::into_fluxion_stream::IntoFluxionStream;
    /// use fluxion_test_utils::sequenced::Sequenced;
    /// use futures::StreamExt;
    ///
    /// # use anyhow::Result;
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() -> Result<()> {
    /// let (tx, rx) = unbounded::<Sequenced<i32>>();
    /// let stream = rx.into_fluxion_stream();
    ///
    /// tx.try_send(Sequenced::with_timestamp(1, 10))?;
    /// tx.try_send(Sequenced::with_timestamp(2, 20))?;
    /// drop(tx);
    ///
    /// let items: Vec<_> = stream.collect().await;
    /// assert_eq!(
    ///     items,
    ///     vec![
    ///         StreamItem::Value(Sequenced::with_timestamp(1, 10)),
    ///         StreamItem::Value(Sequenced::with_timestamp(2, 20)),
    ///     ]
    /// );
    /// # Ok(())
    /// # }
    /// ```
    fn into_fluxion_stream(self) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync;

    /// Emits, for each message the receiver takes, the timestamped item `mapper` builds from it,
    /// as a `StreamItem::Value`.
    ///
    /// `mapper` runs once per message, as the stream is polled. Otherwise the stream behaves as
    /// [`into_fluxion_stream`](IntoFluxionStream::into_fluxion_stream)'s: in channel order, ending
    /// when every sender has been dropped and the channel is empty. Use it to stamp raw messages,
    /// or to bring several channels to one item type.
    ///
    /// # Errors
    ///
    /// Never emits an `Error` item.
    ///
    /// # Timestamps
    ///
    /// Each item carries the timestamp `mapper` gives it.
    ///
    /// # Runtimes
    ///
    /// Every runtime.
    ///
    /// # Example
    ///
    /// ```
    /// use async_channel::unbounded;
    /// use fluxion_core::stream_item::StreamItem;
    /// use fluxion_rx::stream::into_fluxion_stream::into_fluxion_stream::IntoFluxionStream;
    /// use fluxion_test_utils::sequenced::Sequenced;
    /// use futures::StreamExt;
    ///
    /// # use anyhow::Result;
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() -> Result<()> {
    /// let (tx, rx) = unbounded::<(i32, u64)>();
    /// let stream = rx.into_fluxion_stream_map(|(reading, at)| Sequenced::with_timestamp(reading, at));
    ///
    /// tx.try_send((7, 100))?;
    /// tx.try_send((8, 105))?;
    /// drop(tx);
    ///
    /// let items: Vec<_> = stream.collect().await;
    /// assert_eq!(
    ///     items,
    ///     vec![
    ///         StreamItem::Value(Sequenced::with_timestamp(7, 100)),
    ///         StreamItem::Value(Sequenced::with_timestamp(8, 105)),
    ///     ]
    /// );
    /// # Ok(())
    /// # }
    /// ```
    fn into_fluxion_stream_map<U, F>(
        self,
        mapper: F,
    ) -> Pin<Box<dyn MaybeSendStream<Item = StreamItem<U>>>>
    where
        F: FnMut(T) -> U + 'static + MaybeSend + MaybeSync,
        U: Timestamped + Clone + Debug + Ord + Unpin + 'static + MaybeSend + MaybeSync;
}

impl<T: 'static + MaybeSend + MaybeSync> IntoFluxionStream<T> for Receiver<T> {
    fn into_fluxion_stream(self) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync {
        Box::pin(self.map(StreamItem::Value))
    }

    fn into_fluxion_stream_map<U, F>(
        self,
        mut mapper: F,
    ) -> Pin<Box<dyn MaybeSendStream<Item = StreamItem<U>>>>
    where
        F: FnMut(T) -> U + 'static + MaybeSend + MaybeSync,
        U: Timestamped + Clone + Debug + Ord + Unpin + 'static + MaybeSend + MaybeSync,
    {
        Box::pin(self.map(move |value| StreamItem::Value(mapper(value))))
    }
}

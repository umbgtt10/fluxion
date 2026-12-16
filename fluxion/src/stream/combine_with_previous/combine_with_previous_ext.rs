// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::stream::with_previous::WithPrevious;
use alloc::boxed::Box;
use core::fmt::Debug;
use fluxion_core::fluxion::Fluxion;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use futures::{future::ready, Stream, StreamExt};

/// The [`combine_with_previous`](CombineWithPreviousExt::combine_with_previous) operator, on every
/// stream of [`StreamItem`]s.
pub trait CombineWithPreviousExt<T>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion,
    T::Inner: Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    /// Emits each value paired with the value before it, as a [`WithPrevious`].
    ///
    /// The first value is emitted with no previous one. Each later value is emitted with the value
    /// that came before it, which the operator holds as a clone: one item, never more. Every value
    /// gives one item; nothing is dropped or reordered, and the stream ends when the source ends.
    ///
    /// # Errors
    ///
    /// An `Error` item is passed on and leaves the held value as it is: the value after the error
    /// is paired with the last value before it. The stream continues.
    ///
    /// # Timestamps
    ///
    /// A [`WithPrevious`] has the timestamp of its `current` value; both values keep their own.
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
    /// use fluxion_rx::stream::combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt;
    /// use fluxion_rx::stream::with_previous::WithPrevious;
    /// use fluxion_test_utils::helpers::test_channel_with_errors;
    /// use fluxion_test_utils::sequenced::Sequenced;
    /// use futures::StreamExt;
    ///
    /// # use anyhow::Result;
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() -> Result<()> {
    /// let (tx, source) = test_channel_with_errors::<Sequenced<i32>>();
    /// let pairs = source.combine_with_previous();
    ///
    /// let first = Sequenced::with_timestamp(1, 1);
    /// let second = Sequenced::with_timestamp(2, 3);
    /// tx.unbounded_send(StreamItem::Value(first.clone()))?;
    /// tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("glitch")))?;
    /// tx.unbounded_send(StreamItem::Value(second.clone()))?;
    /// drop(tx);
    ///
    /// let items: Vec<_> = pairs.collect().await;
    /// assert_eq!(items.len(), 3);
    /// assert_eq!(items[0], StreamItem::Value(WithPrevious::new(None, first.clone())));
    /// assert!(items[1].is_error());
    /// assert_eq!(items[2], StreamItem::Value(WithPrevious::new(Some(first), second)));
    /// # Ok(())
    /// # }
    /// ```
    fn combine_with_previous(
        self,
    ) -> impl Stream<Item = StreamItem<WithPrevious<T>>> + MaybeSend + MaybeSync;
}

impl<T, S> CombineWithPreviousExt<T> for S
where
    S: Stream<Item = StreamItem<T>> + Sized + MaybeSend + MaybeSync + 'static,
    T: Fluxion,
    T::Inner: Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    fn combine_with_previous(
        self,
    ) -> impl Stream<Item = StreamItem<WithPrevious<T>>> + MaybeSend + MaybeSync {
        Box::pin(
            self.scan(None, |state: &mut Option<T>, item: StreamItem<T>| {
                ready(Some(match item {
                    StreamItem::Value(current) => {
                        let previous = state.take();
                        *state = Some(current.clone());
                        StreamItem::Value(WithPrevious::new(previous, current))
                    }
                    StreamItem::Error(e) => StreamItem::Error(e),
                }))
            }),
        )
    }
}

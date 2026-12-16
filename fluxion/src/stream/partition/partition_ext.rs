// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::fluxion_task::FluxionTask;
use crate::stream::partition::partitioned::Partitioned;
use crate::stream::partition::partitioned_stream::PartitionedStream;
use alloc::boxed::Box;
use alloc::sync::Arc;
use core::fmt::Debug;
use fluxion_core::fluxion::Fluxion;
use fluxion_core::fluxion_subject::FluxionSubject;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use futures::future::{select, Either};
use futures::{Stream, StreamExt};

/// The [`partition`](PartitionExt::partition) operator, on every stream of [`StreamItem`]s.
pub trait PartitionExt<T>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    /// Splits the stream in two: a [`Partitioned`] whose `matching` stream emits the values the
    /// predicate accepts, and whose `non_matching` stream emits the others.
    ///
    /// The call spawns a task on the selected runtime ([`FluxionTask`]); under Tokio it must be
    /// made inside a runtime. The task reads the source and sends each value, in arrival order, to
    /// one of the two streams; the predicate receives the value's inner value. Both streams exist
    /// before the task starts, so no value is lost, and each buffers what its consumer has not
    /// read yet, without bound. Dropping one stream discards what is routed to it; the other goes
    /// on. Dropping both cancels the task, which stops once the source has no item ready, and
    /// drops the source. Both streams end when the source ends.
    ///
    /// # Errors
    ///
    /// The first `Error` item is sent to both streams, and both then end: no further item is read
    /// from the source.
    ///
    /// # Timestamps
    ///
    /// A value keeps its own timestamp: each stream emits the source's items.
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
    /// use fluxion_rx::stream::partition::partition_ext::PartitionExt;
    /// use fluxion_rx::stream::partition::partitioned::Partitioned;
    /// use fluxion_test_utils::helpers::test_channel_with_errors;
    /// use fluxion_test_utils::sequenced::Sequenced;
    /// use futures::StreamExt;
    ///
    /// # use anyhow::Result;
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() -> Result<()> {
    /// let (tx, source) = test_channel_with_errors::<Sequenced<i32>>();
    /// let Partitioned { matching, non_matching } = source.partition(|n: &i32| n % 2 == 0);
    ///
    /// tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 1)))?;
    /// tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(2, 2)))?;
    /// tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("corrupt frame")))?;
    /// tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(4, 4)))?;
    ///
    /// let evens: Vec<_> = matching.collect().await;
    /// let odds: Vec<_> = non_matching.collect().await;
    /// assert_eq!(evens.len(), 2);
    /// assert_eq!(evens[0], StreamItem::Value(Sequenced::with_timestamp(2, 2)));
    /// assert!(evens[1].is_error());
    /// assert_eq!(odds.len(), 2);
    /// assert_eq!(odds[0], StreamItem::Value(Sequenced::with_timestamp(1, 1)));
    /// assert!(odds[1].is_error());
    /// # Ok(())
    /// # }
    /// ```
    fn partition<F>(self, predicate: F) -> Partitioned<T>
    where
        Self: Unpin + MaybeSend + MaybeSync + 'static,
        F: Fn(&T::Inner) -> bool + MaybeSend + MaybeSync + 'static;
}

impl<S, T> PartitionExt<T> for S
where
    S: Stream<Item = StreamItem<T>>,
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    fn partition<F>(self, predicate: F) -> Partitioned<T>
    where
        Self: Unpin + MaybeSend + MaybeSync + 'static,
        F: Fn(&T::Inner) -> bool + MaybeSend + MaybeSync + 'static,
    {
        let true_subject = FluxionSubject::<T>::new();
        let false_subject = FluxionSubject::<T>::new();

        let true_stream = true_subject
            .subscribe()
            .unwrap_or_else(|_| unreachable!("fresh subject should allow subscription"));
        let false_stream = false_subject
            .subscribe()
            .unwrap_or_else(|_| unreachable!("fresh subject should allow subscription"));

        let task = FluxionTask::spawn(|cancel| async move {
            let mut stream = self;
            while let Either::Left((stream_item, _)) =
                select(stream.next(), cancel.cancelled()).await
            {
                match stream_item {
                    Some(StreamItem::Value(value)) => {
                        let inner = value.clone().into_inner();
                        if predicate(&inner) {
                            if true_subject.next(value).is_err() {}
                        } else if false_subject.next(value).is_err() {
                        }
                    }
                    Some(StreamItem::Error(e)) => {
                        let _ = true_subject.error(e.clone());
                        let _ = false_subject.error(e);
                        break;
                    }
                    None => {
                        break;
                    }
                }
            }
            true_subject.close();
            false_subject.close();
        });

        let task = Arc::new(task);

        Partitioned {
            matching: PartitionedStream::new(Box::pin(true_stream), task.clone()),
            non_matching: PartitionedStream::new(Box::pin(false_stream), task),
        }
    }
}

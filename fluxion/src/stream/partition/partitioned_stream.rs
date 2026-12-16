// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::fluxion_task::FluxionTask;
use alloc::boxed::Box;
use alloc::sync::Arc;
use core::fmt::{Debug, Formatter, Result as FmtResult};
use core::pin::Pin;
use core::task::{Context, Poll};
use fluxion_core::fluxion::Fluxion;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_send_stream::MaybeSendStream;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use futures::Stream;

type InnerStream<T> = Pin<Box<dyn MaybeSendStream<Item = StreamItem<T>> + 'static>>;

/// One of the two streams of a [`Partitioned`](crate::stream::partition::partitioned::Partitioned).
///
/// It shares the routing task with the other stream. When both are dropped the task is
/// cancelled: it stops once the source has no item ready, and drops the source.
///
/// # Example
///
/// ```
/// use fluxion_rx::stream::partition::partition_ext::PartitionExt;
/// use fluxion_test_utils::helpers::test_channel;
/// use fluxion_test_utils::sequenced::Sequenced;
/// use tokio::task::yield_now;
///
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() {
/// let (tx, source) = test_channel::<Sequenced<i32>>();
/// let partitioned = source.partition(|n: &i32| *n > 0);
///
/// drop(partitioned);
/// yield_now().await;
///
/// assert!(tx.is_closed());
/// # }
/// ```
pub struct PartitionedStream<T: Fluxion>
where
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    inner: InnerStream<T>,
    _task: Arc<FluxionTask>,
}

impl<T: Fluxion> PartitionedStream<T>
where
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    /// A stream reading `inner` and keeping the routing `task` alive; `partition` builds both.
    pub fn new(inner: InnerStream<T>, task: Arc<FluxionTask>) -> Self {
        Self { inner, _task: task }
    }
}

impl<T: Fluxion> Debug for PartitionedStream<T>
where
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("PartitionedStream")
            .field("inner", &"<stream>")
            .finish()
    }
}

impl<T: Fluxion> Stream for PartitionedStream<T>
where
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    type Item = StreamItem<T>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        self.inner.as_mut().poll_next(cx)
    }
}

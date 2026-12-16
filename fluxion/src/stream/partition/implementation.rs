// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::fluxion_task::FluxionTask;

#[derive(Debug)]
pub struct TaskGuard {
    pub(crate) task: FluxionTask,
}

impl Drop for TaskGuard {
    fn drop(&mut self) {
        self.task.cancel();
    }
}

macro_rules! define_partition_impl {
    ($($bounds:tt)*) => {
        use super::implementation::TaskGuard;
        use alloc::boxed::Box;
        use alloc::sync::Arc;
        use core::fmt::Debug;
        use core::pin::Pin;
        use core::task::{Context, Poll};
        use crate::runtime::fluxion_task::FluxionTask;
        use fluxion_core::{Fluxion, FluxionSubject, StreamItem};
        use futures::future::{select, Either};
        use futures::{Stream, StreamExt};

        type InnerStream<T> = Pin<Box<dyn Stream<Item = StreamItem<T>> + $($bounds)* 'static>>;

        pub struct PartitionedStream<T: Fluxion>
        where
            T::Inner: Clone + Debug + Ord + Unpin + $($bounds)* 'static,
            T::Timestamp: Debug + Ord + Copy + $($bounds)* 'static,
        {
            inner: InnerStream<T>,
            _guard: Arc<TaskGuard>,
        }

        impl<T: Fluxion> Debug for PartitionedStream<T>
        where
            T::Inner: Clone + Debug + Ord + Unpin + $($bounds)* 'static,
            T::Timestamp: Debug + Ord + Copy + $($bounds)* 'static,
        {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.debug_struct("PartitionedStream")
                    .field("inner", &"<stream>")
                    .finish()
            }
        }

        impl<T: Fluxion> Stream for PartitionedStream<T>
        where
            T::Inner: Clone + Debug + Ord + Unpin + $($bounds)* 'static,
            T::Timestamp: Debug + Ord + Copy + $($bounds)* 'static,
        {
            type Item = StreamItem<T>;

            fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
                self.inner.as_mut().poll_next(cx)
            }
        }

        pub trait PartitionExt<T>: Stream<Item = StreamItem<T>> + Sized
        where
            T: Fluxion,
            T::Inner: Clone + Debug + Ord + Unpin + $($bounds)* 'static,
            T::Timestamp: Debug + Ord + Copy + $($bounds)* 'static,
        {
            fn partition<F>(self, predicate: F) -> (PartitionedStream<T>, PartitionedStream<T>)
            where
                Self: Unpin + $($bounds)* 'static,
                F: Fn(&T::Inner) -> bool + $($bounds)* 'static;
        }

        impl<S, T> PartitionExt<T> for S
        where
            S: Stream<Item = StreamItem<T>>,
            T: Fluxion,
            T::Inner: Clone + Debug + Ord + Unpin + $($bounds)* 'static,
            T::Timestamp: Debug + Ord + Copy + $($bounds)* 'static,
        {
            fn partition<F>(self, predicate: F) -> (PartitionedStream<T>, PartitionedStream<T>)
            where
                Self: Unpin + $($bounds)* 'static,
                F: Fn(&T::Inner) -> bool + $($bounds)* 'static,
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
                                    if true_subject.next(value).is_err() {
                                    }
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

                let guard = Arc::new(TaskGuard { task });

                (
                    PartitionedStream {
                        inner: Box::pin(true_stream),
                        _guard: guard.clone(),
                    },
                    PartitionedStream {
                        inner: Box::pin(false_stream),
                        _guard: guard,
                    },
                )
            }
        }
    };
}

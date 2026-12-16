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

pub trait PartitionExt<T>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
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

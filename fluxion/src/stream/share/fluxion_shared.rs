// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::fluxion_task::FluxionTask;
use alloc::boxed::Box;
use core::pin::Pin;
use fluxion_core::fluxion_subject::FluxionSubject;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_send_stream::MaybeSendStream;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use fluxion_core::subject_error::SubjectError;
use futures::{
    future::{select, Either},
    Stream, StreamExt,
};

pub type SharedBoxStream<T> = Pin<Box<dyn MaybeSendStream<Item = StreamItem<T>> + 'static>>;

pub struct FluxionShared<T: Clone + MaybeSend + MaybeSync + 'static> {
    subject: FluxionSubject<T>,
    _task: FluxionTask,
}

impl<T: Clone + MaybeSend + MaybeSync + 'static> FluxionShared<T> {
    pub fn new<S>(source: S) -> Self
    where
        S: Stream<Item = StreamItem<T>> + Unpin + MaybeSend + MaybeSync + 'static,
    {
        let subject = FluxionSubject::new();
        let subject_clone = subject.clone();

        let task = FluxionTask::spawn(|cancel| async move {
            let mut stream = source;
            while let Either::Left((stream_item, _)) =
                select(stream.next(), cancel.cancelled()).await
            {
                match stream_item {
                    Some(StreamItem::Value(v)) => {
                        if subject_clone.next(v).is_err() {
                            break;
                        }
                    }
                    Some(StreamItem::Error(e)) => {
                        let _ = subject_clone.error(e);
                        break;
                    }
                    None => {
                        break;
                    }
                }
            }
            subject_clone.close();
        });

        Self {
            subject,
            _task: task,
        }
    }

    pub fn is_closed(&self) -> bool {
        self.subject.is_closed()
    }

    pub fn subscribe(&self) -> Result<SharedBoxStream<T>, SubjectError> {
        Ok(Box::pin(self.subject.subscribe()?))
    }

    pub fn subscriber_count(&self) -> usize {
        self.subject.subscriber_count()
    }
}

impl<T: Clone + MaybeSend + MaybeSync + 'static> Drop for FluxionShared<T> {
    fn drop(&mut self) {
        self.subject.close();
    }
}

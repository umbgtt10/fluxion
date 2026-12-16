// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::fluxion_mutex::Mutex;
use crate::maybe_send::MaybeSend;
use crate::maybe_send_stream::MaybeSendStream;
use crate::maybe_sync::MaybeSync;
use crate::{FluxionError, StreamItem, SubjectError};
use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;
use async_channel::unbounded;
use async_channel::Sender;
use core::pin::Pin;

pub(crate) struct SubjectState<T> {
    pub(crate) closed: bool,
    pub(crate) senders: Vec<Sender<StreamItem<T>>>,
}

type SubjectBoxStream<T> = Pin<Box<dyn MaybeSendStream<Item = StreamItem<T>> + 'static>>;

pub struct FluxionSubject<T: Clone + MaybeSend + MaybeSync + 'static> {
    state: Arc<Mutex<SubjectState<T>>>,
}

impl<T: Clone + MaybeSend + MaybeSync + 'static> FluxionSubject<T> {
    #[must_use]
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(SubjectState {
                closed: false,
                senders: Vec::new(),
            })),
        }
    }

    pub fn close(&self) {
        let mut state = self.state.lock();
        state.closed = true;
        state.senders.clear();
    }

    pub fn error(&self, err: FluxionError) -> Result<(), SubjectError> {
        let result = self.send(StreamItem::Error(err));
        self.close();
        result
    }

    #[must_use]
    pub fn is_closed(&self) -> bool {
        self.state.lock().closed
    }

    pub fn next(&self, value: T) -> Result<(), SubjectError> {
        self.send(StreamItem::Value(value))
    }

    pub fn send(&self, item: StreamItem<T>) -> Result<(), SubjectError> {
        let mut state = self.state.lock();
        if state.closed {
            return Err(SubjectError::Closed);
        }

        let mut next_senders = Vec::with_capacity(state.senders.len());

        for tx in state.senders.drain(..) {
            if tx.try_send(item.clone()).is_ok() {
                next_senders.push(tx);
            }
        }

        state.senders = next_senders;
        Ok(())
    }

    pub fn subscribe(&self) -> Result<SubjectBoxStream<T>, SubjectError> {
        let mut state = self.state.lock();
        if state.closed {
            return Err(SubjectError::Closed);
        }

        let (tx, rx) = unbounded();
        state.senders.push(tx);
        Ok(Box::pin(rx))
    }

    #[must_use]
    pub fn subscriber_count(&self) -> usize {
        self.state.lock().senders.len()
    }
}

impl<T: Clone + MaybeSend + MaybeSync + 'static> Default for FluxionSubject<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Clone + MaybeSend + MaybeSync + 'static> Clone for FluxionSubject<T> {
    fn clone(&self) -> Self {
        Self {
            state: self.state.clone(),
        }
    }
}

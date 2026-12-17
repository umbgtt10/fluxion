// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::domain::{TimestampedEvent, events::UnifiedEvent};
use crate::legacy::message_queue::LegacyMessageQueue;
use fluxion_core::cancellation_token::CancellationToken;
use futures::channel::mpsc::unbounded;
use futures::{Stream, StreamExt};
use tokio::spawn;
use tokio::task::JoinHandle;

pub struct OrderAdapter {
    task_handle: Option<JoinHandle<()>>,
}

impl OrderAdapter {
    pub fn new() -> Self {
        Self { task_handle: None }
    }

    pub fn start(
        &mut self,
        cancel_token: CancellationToken,
    ) -> impl Stream<Item = TimestampedEvent> + Send + Unpin + use<> {
        let (order_tx, order_rx) = unbounded();

        let mq = LegacyMessageQueue::new();
        let task_handle = spawn(async move {
            mq.consume_orders(order_tx, cancel_token).await;
        });

        self.task_handle = Some(task_handle);

        order_rx.map(|order| TimestampedEvent::new(UnifiedEvent::OrderReceived(order)))
    }

    pub async fn shutdown(mut self) {
        if let Some(handle) = self.task_handle.take() {
            let _ = handle.await;
        }
    }
}

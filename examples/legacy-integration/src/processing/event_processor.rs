// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::domain::{TimestampedEvent, events::UnifiedEvent, repository::OrderAnalytics};
use crate::processing::event_handler::{print_final_analytics, process_event};
use anyhow::Result;
use fluxion_core::cancellation_token::CancellationToken;
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::exec::subscribe::subscribe_ext::SubscribeExt;
use futures::lock::Mutex as FutureMutex;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;
use tokio::task::JoinHandle;
use tokio::time::sleep;

#[derive(Debug, thiserror::Error)]
#[error("Processing error: {0}")]
struct ProcessingError(String);

pub struct EventProcessor {
    pub task_handle: JoinHandle<Result<()>>,
}

impl EventProcessor {
    pub fn start(
        stream: impl SubscribeExt<StreamItem<TimestampedEvent>> + Unpin + Send + 'static,
        cancel: CancellationToken,
    ) -> Self {
        let task_handle = tokio::spawn(Self::process_events(stream, cancel));
        Self { task_handle }
    }

    async fn process_events(
        stream: impl SubscribeExt<StreamItem<TimestampedEvent>> + Unpin + Send + 'static,
        cancel: CancellationToken,
    ) -> Result<()> {
        let event_count = Arc::new(AtomicU32::new(0));
        let analytics = Arc::new(FutureMutex::new(OrderAnalytics::default()));

        let result = stream
            .subscribe(
                {
                    let event_count = event_count.clone();
                    let analytics = analytics.clone();
                    move |stream_item: StreamItem<TimestampedEvent>, cancel: CancellationToken| {
                        let event_count = event_count.clone();
                        let analytics = analytics.clone();
                        async move {
                            if cancel.is_cancelled() {
                                return Err(ProcessingError("Cancelled".to_string()));
                            }

                            match stream_item {
                                StreamItem::Value(timestamped_event) => {
                                    let count = event_count.fetch_add(1, Ordering::SeqCst) + 1;
                                    let event = &timestamped_event.event;

                                    if let UnifiedEvent::OrderReceived(order) = event {
                                        analytics.lock().await.add_order(order);
                                    }

                                    let analytics_snapshot = analytics.lock().await.clone();
                                    process_event(event, count, &analytics_snapshot);

                                    sleep(Duration::from_millis(100)).await;
                                }
                                StreamItem::Error(_) => {}
                            }

                            Ok(())
                        }
                    }
                },
                |_| {},
                Some(cancel.clone()),
            )
            .await;

        let count = event_count.load(Ordering::SeqCst);
        let analytics_final = analytics.lock().await.clone();

        match result {
            Ok(()) => {
                println!("\n?? Stream ended");
                print_final_analytics(&analytics_final, count, false);
                Ok(())
            }
            Err(e) => {
                let error_msg = e.to_string();
                if error_msg.contains("Cancelled") {
                    print_final_analytics(&analytics_final, count, true);
                    Ok(())
                } else {
                    Err(anyhow::anyhow!("Processing failed: {}", error_msg))
                }
            }
        }
    }
}

// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::fluxion_task::FluxionTask;
use event_listener::Event;
use futures::lock::Mutex as FutureMutex;

#[derive(Debug)]
struct ProcessingState<T> {
    pub item: Option<T>,
    pub is_processing: bool,
}

/// The state [`subscribe_latest`] shares with the task it spawns: the item
/// waiting, whether a handler is running, and the task's [`FluxionTask`].
///
/// [`subscribe_latest`]: crate::exec::subscribe_latest::subscribe_latest_ext::SubscribeLatestExt::subscribe_latest
#[derive(Debug)]
pub struct SubscribeLatestContext<T> {
    state: FutureMutex<ProcessingState<T>>,
    processing_complete: Event,
    task: FutureMutex<Option<FluxionTask>>,
}

impl<T> SubscribeLatestContext<T> {
    pub async fn abandon_processing(&self) {
        let mut state = self.state.lock().await;
        state.item = None;
        state.is_processing = false;
    }

    pub async fn enqueue_and_try_start_processing(&self, value: T) -> bool {
        let mut state = self.state.lock().await;
        state.item = Some(value);

        if state.is_processing {
            false
        } else {
            state.is_processing = true;
            true
        }
    }

    pub async fn finish_processing_and_check_for_next(&self) -> bool {
        let mut state = self.state.lock().await;

        if state.item.is_some() {
            true
        } else {
            state.is_processing = false;
            false
        }
    }

    pub async fn get_item(&self) -> Option<T>
    where
        T: Clone,
    {
        let mut state = self.state.lock().await;
        state.item.take().map_or_else(
            || {
                error!("subscribe_latest: get_item called with no current item; marking idle");
                state.is_processing = false;
                None
            },
            |item| Some(item),
        )
    }

    pub fn notify_task_complete(&self) {
        self.processing_complete.notify(usize::MAX);
    }

    pub async fn set_task(&self, task: FluxionTask) {
        *self.task.lock().await = Some(task);
    }

    pub async fn wait_for_processing_complete(&self) {
        loop {
            let listener = self.processing_complete.listen();
            if !self.state.lock().await.is_processing {
                return;
            }
            listener.await;
        }
    }
}

impl<T> Default for SubscribeLatestContext<T> {
    fn default() -> Self {
        Self {
            state: FutureMutex::new(ProcessingState {
                item: None,
                is_processing: false,
            }),
            processing_complete: Event::new(),
            task: FutureMutex::new(None),
        }
    }
}

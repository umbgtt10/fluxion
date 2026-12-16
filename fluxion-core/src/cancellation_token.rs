// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::cancelled::Cancelled;
use alloc::sync::Arc;
use core::sync::atomic::{AtomicBool, Ordering};
use event_listener::{Event, EventListener};

/// Runtime-agnostic cancellation token.
///
/// A `CancellationToken` can be cloned to create multiple handles to the same
/// cancellation state. When `cancel()` is called on any clone, all waiters on
/// `cancelled()` will be notified.
///
/// # Example
///
/// ```
/// use fluxion_core::cancellation_token::CancellationToken;
///
/// # async fn example() {
/// let token = CancellationToken::new();
/// let token_clone = token.clone();
///
/// tokio::spawn(async move {
///     token_clone.cancelled().await;
///     println!("Cancelled!");
/// });
///
/// // Cancel from another task
/// token.cancel();
/// # }
/// ```
#[derive(Clone, Debug)]
pub struct CancellationToken {
    state: Arc<TokenState>,
}

#[derive(Debug)]
struct TokenState {
    pub cancelled: AtomicBool,
    pub event: Event,
}

impl CancellationToken {
    pub fn new() -> Self {
        Self {
            state: Arc::new(TokenState {
                cancelled: AtomicBool::new(false),
                event: Event::new(),
            }),
        }
    }

    pub fn cancel(&self) {
        self.state.cancelled.store(true, Ordering::Release);
        self.state.event.notify(usize::MAX);
    }

    pub fn cancelled(&self) -> Cancelled<'_> {
        Cancelled::new(self)
    }

    pub fn is_cancelled(&self) -> bool {
        self.state.cancelled.load(Ordering::Acquire)
    }

    pub fn listen(&self) -> EventListener {
        self.state.event.listen()
    }
}

impl Default for CancellationToken {
    fn default() -> Self {
        Self::new()
    }
}

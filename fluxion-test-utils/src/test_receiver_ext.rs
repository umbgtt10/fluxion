// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use core::future::Future;
use futures::channel::mpsc::UnboundedReceiver;
use futures::stream::StreamExt;
use std::time::Duration;
use tokio::select;
use tokio::time::sleep;

/// An unbounded receiver's assertions for tests, each bounded by a timeout.
pub trait TestReceiverExt<T> {
    /// Asserts that nothing arrives within the timeout.
    ///
    /// # Panics
    ///
    /// Panics if an item is received within the timeout.
    fn assert_no_recv(&mut self, timeout_ms: u64) -> impl Future<Output = ()>;

    /// Receives a value, waiting up to the timeout.
    ///
    /// # Panics
    ///
    /// Panics if no item is received within the timeout.
    fn recv_timeout(&mut self, timeout_ms: u64) -> impl Future<Output = Option<T>>;
}

impl<T> TestReceiverExt<T> for UnboundedReceiver<T> {
    async fn assert_no_recv(&mut self, timeout_ms: u64) {
        select! {
            item = self.next() => {
                if item.is_some() { panic!("Unexpected item received within {} ms", timeout_ms) }
            }
            () = sleep(Duration::from_millis(timeout_ms)) => {
            }
        }
    }

    async fn recv_timeout(&mut self, timeout_ms: u64) -> Option<T> {
        select! {
            item = self.next() => item,
            () = sleep(Duration::from_millis(timeout_ms)) => {
                panic!("Timeout: No item received within {} ms", timeout_ms)
            }
        }
    }
}

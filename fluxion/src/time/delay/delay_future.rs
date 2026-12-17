// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::runtime::Runtime;
use crate::runtime::timer::Timer;
use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll};
use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::stream_item::StreamItem;
use pin_project::pin_project;

/// One value in flight in a [`DelayStream`]: resolves to it, as a
/// `StreamItem::Value`, when its sleep completes.
///
/// # Panics
///
/// Polled again after it resolved.
///
/// [`DelayStream`]: crate::time::delay::delay_stream::DelayStream
#[pin_project]
pub struct DelayFuture<T, R>
where
    T: HasTimestamp<Timestamp = R::Instant>,
    R: Runtime,
{
    #[pin]
    delay: <R::Timer as Timer>::Sleep,
    value: Option<T>,
}

impl<T, R> DelayFuture<T, R>
where
    T: HasTimestamp<Timestamp = R::Instant>,
    R: Runtime,
{
    /// Holds `value` until `delay` completes.
    pub fn new(delay: <R::Timer as Timer>::Sleep, value: T) -> Self {
        Self {
            delay,
            value: Some(value),
        }
    }
}

impl<T, R: Runtime> Future for DelayFuture<T, R>
where
    T: HasTimestamp<Timestamp = R::Instant>,
{
    type Output = StreamItem<T>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.project();
        match this.delay.poll(cx) {
            Poll::Ready(()) => {
                if let Some(value) = this.value.take() {
                    Poll::Ready(StreamItem::Value(value))
                } else {
                    unreachable!("DelayFuture polled after completion")
                }
            }
            Poll::Pending => Poll::Pending,
        }
    }
}

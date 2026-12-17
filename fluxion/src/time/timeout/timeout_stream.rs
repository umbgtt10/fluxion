// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::runtime::Runtime;
use crate::runtime::timer::Timer;
use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll};
use core::time::Duration;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::stream_item::StreamItem;
use futures::Stream;
use pin_project::pin_project;

/// The stream behind [`TimeoutExt::timeout`], which returns it boxed, on
/// [`DefaultRuntime`].
///
/// [`TimeoutExt::timeout`]: crate::time::timeout::timeout_ext::TimeoutExt::timeout
/// [`DefaultRuntime`]: crate::time::default_runtime::DefaultRuntime
#[pin_project]
pub struct TimeoutStream<S, T, R>
where
    S: Stream<Item = StreamItem<T>>,
    T: HasTimestamp<Timestamp = R::Instant>,
    R: Runtime,
{
    #[pin]
    stream: S,
    duration: Duration,
    #[pin]
    sleep: Option<<R::Timer as Timer>::Sleep>,
    is_done: bool,
}

impl<S, T, R> TimeoutStream<S, T, R>
where
    S: Stream<Item = StreamItem<T>>,
    T: HasTimestamp<Timestamp = R::Instant>,
    R: Runtime,
{
    /// Guards `stream` with a timeout of `duration` on the timer of runtime `R`;
    /// the timer starts at the first poll.
    pub fn new(stream: S, duration: Duration) -> Self {
        Self {
            stream,
            duration,
            sleep: None,
            is_done: false,
        }
    }
}

impl<S, T, R> Stream for TimeoutStream<S, T, R>
where
    S: Stream<Item = StreamItem<T>>,
    T: HasTimestamp<Timestamp = R::Instant>,
    R: Runtime,
{
    type Item = StreamItem<T>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let mut this = self.project();

        if *this.is_done {
            return Poll::Ready(None);
        }

        match this.stream.poll_next(cx) {
            Poll::Ready(Some(item)) => {
                this.sleep
                    .set(Some(R::Timer::default().sleep_future(*this.duration)));
                return Poll::Ready(Some(item));
            }
            Poll::Ready(None) => {
                *this.is_done = true;
                return Poll::Ready(None);
            }
            Poll::Pending => {}
        }

        if this.sleep.is_none() {
            this.sleep
                .set(Some(R::Timer::default().sleep_future(*this.duration)));
        }

        match this.sleep.as_mut().as_pin_mut().map(|sleep| sleep.poll(cx)) {
            Some(Poll::Ready(_)) => {
                *this.is_done = true;
                Poll::Ready(Some(StreamItem::Error(FluxionError::timeout_error(
                    "Timeout",
                ))))
            }
            _ => Poll::Pending,
        }
    }
}

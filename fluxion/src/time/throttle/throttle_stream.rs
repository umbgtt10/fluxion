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
use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::stream_item::StreamItem;
use futures::Stream;
use pin_project::pin_project;

/// The stream behind [`ThrottleExt::throttle`], which returns it boxed, on
/// [`DefaultRuntime`].
///
/// [`ThrottleExt::throttle`]: crate::time::throttle::throttle_ext::ThrottleExt::throttle
/// [`DefaultRuntime`]: crate::time::default_runtime::DefaultRuntime
#[pin_project]
pub struct ThrottleStream<S, T, R>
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
    throttling: bool,
}

impl<S, T, R> ThrottleStream<S, T, R>
where
    S: Stream<Item = StreamItem<T>>,
    T: HasTimestamp<Timestamp = R::Instant>,
    R: Runtime,
{
    /// Throttles `stream` by `duration` on the timer of runtime `R`.
    pub fn new(stream: S, duration: Duration) -> Self {
        Self {
            stream,
            duration,
            sleep: None,
            throttling: false,
        }
    }
}

impl<S, T, R> Stream for ThrottleStream<S, T, R>
where
    S: Stream<Item = StreamItem<T>>,
    T: HasTimestamp<Timestamp = R::Instant>,
    R: Runtime,
{
    type Item = StreamItem<T>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let mut this = self.project();

        loop {
            if *this.throttling {
                if let Some(sleep) = this.sleep.as_mut().as_pin_mut() {
                    match sleep.poll(cx) {
                        Poll::Ready(_) => {
                            *this.throttling = false;
                        }
                        Poll::Pending => {}
                    }
                }
            }

            match this.stream.as_mut().poll_next(cx) {
                Poll::Ready(Some(StreamItem::Value(value))) => {
                    if !*this.throttling {
                        this.sleep
                            .set(Some(R::Timer::default().sleep_future(*this.duration)));
                        *this.throttling = true;
                        return Poll::Ready(Some(StreamItem::Value(value)));
                    } else {
                        continue;
                    }
                }
                Poll::Ready(Some(StreamItem::Error(err))) => {
                    return Poll::Ready(Some(StreamItem::Error(err)));
                }
                Poll::Ready(None) => {
                    return Poll::Ready(None);
                }
                Poll::Pending => {
                    return Poll::Pending;
                }
            }
        }
    }
}

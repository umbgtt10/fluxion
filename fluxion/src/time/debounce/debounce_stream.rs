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

/// The stream behind [`DebounceExt::debounce`], which returns it boxed, on
/// [`DefaultRuntime`].
///
/// [`DebounceExt::debounce`]: crate::time::debounce::debounce_ext::DebounceExt::debounce
/// [`DefaultRuntime`]: crate::time::default_runtime::DefaultRuntime
#[pin_project]
pub struct DebounceStream<S, T, R>
where
    S: Stream<Item = StreamItem<T>>,
    T: HasTimestamp<Timestamp = R::Instant>,
    R: Runtime,
    R::Timer: Timer,
{
    #[pin]
    stream: S,
    duration: Duration,
    pending_value: Option<StreamItem<T>>,
    #[pin]
    sleep: Option<<R::Timer as Timer>::Sleep>,
    stream_ended: bool,
}

impl<S, T, R> DebounceStream<S, T, R>
where
    S: Stream<Item = StreamItem<T>>,
    T: HasTimestamp<Timestamp = R::Instant>,
    R: Runtime,
    R::Timer: Timer,
{
    /// Debounces `stream` by `duration` on the timer of runtime `R`.
    pub fn new(stream: S, duration: Duration) -> Self {
        Self {
            stream,
            duration,
            pending_value: None,
            sleep: None,
            stream_ended: false,
        }
    }
}

impl<S, T, R> Stream for DebounceStream<S, T, R>
where
    S: Stream<Item = StreamItem<T>>,
    T: HasTimestamp<Timestamp = R::Instant>,
    R: Runtime,
{
    type Item = StreamItem<T>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let mut this = self.project();

        loop {
            if *this.stream_ended {
                if let Some(item) = this.pending_value.take() {
                    return Poll::Ready(Some(item));
                }
                return Poll::Ready(None);
            }

            if this.pending_value.is_some() {
                if let Some(sleep) = this.sleep.as_mut().as_pin_mut() {
                    match sleep.poll(cx) {
                        Poll::Ready(_) => {
                            this.sleep.set(None);
                            let item = this.pending_value.take();
                            return Poll::Ready(item);
                        }
                        Poll::Pending => {}
                    }
                }
            }

            match this.stream.as_mut().poll_next(cx) {
                Poll::Ready(Some(StreamItem::Value(value))) => {
                    let timer = R::Timer::default();
                    this.sleep.set(Some(timer.sleep_future(*this.duration)));

                    *this.pending_value = Some(StreamItem::Value(value));

                    continue;
                }
                Poll::Ready(Some(StreamItem::Error(err))) => {
                    *this.pending_value = None;
                    this.sleep.set(None);
                    return Poll::Ready(Some(StreamItem::Error(err)));
                }
                Poll::Ready(None) => {
                    *this.stream_ended = true;
                    continue;
                }
                Poll::Pending => {
                    return Poll::Pending;
                }
            }
        }
    }
}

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

/// The stream behind [`SampleExt::sample`], which returns it boxed, on
/// [`DefaultRuntime`].
///
/// [`SampleExt::sample`]: crate::time::sample::sample_ext::SampleExt::sample
/// [`DefaultRuntime`]: crate::time::default_runtime::DefaultRuntime
#[pin_project]
pub struct SampleStream<S, T, R>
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
    pending_value: Option<StreamItem<T>>,
    is_done: bool,
}

impl<S, T, R> SampleStream<S, T, R>
where
    S: Stream<Item = StreamItem<T>>,
    T: HasTimestamp<Timestamp = R::Instant>,
    R: Runtime,
{
    /// Samples `stream` every `duration` on the timer of runtime `R`; the first
    /// period starts here.
    pub fn new(stream: S, duration: Duration) -> Self {
        Self {
            stream,
            duration,
            sleep: Some(R::Timer::default().sleep_future(duration)),
            pending_value: None,
            is_done: false,
        }
    }
}

impl<S, T, R> Stream for SampleStream<S, T, R>
where
    S: Stream<Item = StreamItem<T>>,
    T: HasTimestamp<Timestamp = R::Instant> + Clone,
    R: Runtime,
{
    type Item = StreamItem<T>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let mut this = self.project();

        if *this.is_done && this.pending_value.is_none() {
            return Poll::Ready(None);
        }

        loop {
            match this.stream.as_mut().poll_next(cx) {
                Poll::Ready(Some(item)) => match item {
                    StreamItem::Value(_) => {
                        *this.pending_value = Some(item);
                    }
                    StreamItem::Error(_) => {
                        return Poll::Ready(Some(item));
                    }
                },
                Poll::Ready(None) => {
                    *this.is_done = true;
                    return Poll::Ready(None);
                }
                Poll::Pending => {
                    break;
                }
            }
        }

        if let Some(sleep) = this.sleep.as_mut().as_pin_mut() {
            match sleep.poll(cx) {
                Poll::Ready(_) => {
                    this.sleep
                        .set(Some(R::Timer::default().sleep_future(*this.duration)));

                    if let Some(value) = this.pending_value.take() {
                        Poll::Ready(Some(value))
                    } else {
                        Poll::Pending
                    }
                }
                Poll::Pending => Poll::Pending,
            }
        } else {
            unreachable!("sleep future should always be Some after initialization")
        }
    }
}

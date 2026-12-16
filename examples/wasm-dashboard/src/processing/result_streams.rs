// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::processing::CombinedStream;
use fluxion_core::stream_item::StreamItem;
use fluxion_core::timestamped::Timestamped;
use fluxion_rx::time::DebounceExt;
use fluxion_rx::time::DelayExt;
use fluxion_rx::time::SampleExt;
use fluxion_rx::time::ThrottleExt;
use fluxion_rx::time::TimeoutExt;
use futures::stream::Stream;
use futures::StreamExt;
use std::pin::Pin;
use std::time::Duration;

pub type WasmStream<T> = Pin<Box<dyn Stream<Item = StreamItem<T>>>>;

pub struct ResultStreams<'a> {
    combined_stream: &'a CombinedStream,
}

impl<'a> ResultStreams<'a> {
    pub fn new(combined_stream: &'a CombinedStream) -> Self {
        Self { combined_stream }
    }

    pub fn subscribe_debounce(&self) -> WasmStream<u32> {
        Box::pin(
            self.combined_stream
                .subscribe()
                .debounce(Duration::from_millis(700))
                .map(|item| item.map(|timestamped| timestamped.into_inner())),
        )
    }

    pub fn subscribe_delay(&self) -> WasmStream<u32> {
        Box::pin(
            self.combined_stream
                .subscribe()
                .delay(Duration::from_millis(1000))
                .map(|item| item.map(|timestamped| timestamped.into_inner())),
        )
    }

    pub fn subscribe_sample(&self) -> WasmStream<u32> {
        Box::pin(
            self.combined_stream
                .subscribe()
                .sample(Duration::from_millis(1000))
                .map(|item| item.map(|timestamped| timestamped.into_inner())),
        )
    }

    pub fn subscribe_throttle(&self) -> WasmStream<u32> {
        Box::pin(
            self.combined_stream
                .subscribe()
                .throttle(Duration::from_millis(800))
                .map(|item| item.map(|timestamped| timestamped.into_inner())),
        )
    }

    pub fn subscribe_timeout(&self) -> WasmStream<u32> {
        Box::pin(
            self.combined_stream
                .subscribe()
                .timeout(Duration::from_millis(2000))
                .map(|item| item.map(|timestamped| timestamped.into_inner())),
        )
    }
}

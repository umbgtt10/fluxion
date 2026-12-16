// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use async_channel::unbounded;
use async_channel::Sender;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::time::smol_timestamped::SmolTimestamped;
use futures::stream::unfold;
use futures::stream::Stream;
use std::pin::Pin;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Person {
    pub name: String,
    pub age: u32,
}

pub fn person_alice() -> Person {
    Person {
        name: "Alice".to_string(),
        age: 30,
    }
}

pub fn test_channel<T>() -> (
    Sender<SmolTimestamped<T>>,
    Pin<Box<dyn Stream<Item = StreamItem<SmolTimestamped<T>>> + Send + Sync>>,
)
where
    T: Send + 'static,
{
    let (tx, rx) = unbounded();
    let stream = unfold(rx, |rx| async move {
        rx.recv().await.ok().map(|v| (StreamItem::Value(v), rx))
    });
    (tx, Box::pin(stream))
}

#[allow(dead_code)]
pub async fn unwrap_stream<S, T>(stream: &mut S, _timeout_ms: u64) -> Result<T, FluxionError>
where
    S: Stream<Item = StreamItem<T>> + Unpin,
{
    use futures::StreamExt;

    match stream.next().await {
        Some(StreamItem::Value(v)) => Ok(v),
        Some(StreamItem::Error(e)) => Err(e),
        None => Err(FluxionError::stream_error("Stream ended")),
    }
}

// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use async_channel::{Sender, unbounded};
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::runtime::fluxion_task::FluxionTask;
use fluxion_rx::runtime::impls::wasm::wasm_timer::WasmTimer;
use fluxion_rx::runtime::timer::Timer;
use fluxion_rx::time::debounce::debounce_ext::DebounceExt;
use fluxion_rx::time::delay::delay_ext::DelayExt;
use fluxion_rx::time::sample::sample_ext::SampleExt;
use fluxion_rx::time::throttle::throttle_ext::ThrottleExt;
use fluxion_rx::time::timeout::timeout_ext::TimeoutExt;
use fluxion_rx::time::wasm_timestamped::WasmTimestamped;
use futures::channel::oneshot;
use futures::stream::{Stream, unfold};
use gloo_timers::future::sleep;
use std::pin::Pin;
use std::time::Duration;
use wasm_bindgen_test::*;

#[cfg(all(
    feature = "runtime-wasm",
    not(feature = "runtime-tokio"),
    not(feature = "runtime-async-std"),
    not(feature = "runtime-smol")
))]
// Simple test data
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Person {
    pub name: String,
    pub age: u32,
}

#[cfg(all(
    feature = "runtime-wasm",
    not(feature = "runtime-tokio"),
    not(feature = "runtime-async-std"),
    not(feature = "runtime-smol")
))]
pub fn person_alice() -> Person {
    Person {
        name: "Alice".to_string(),
        age: 30,
    }
}

#[cfg(all(
    feature = "runtime-wasm",
    not(feature = "runtime-tokio"),
    not(feature = "runtime-async-std"),
    not(feature = "runtime-smol")
))]
pub fn test_channel<T>() -> (Sender<T>, Pin<Box<dyn Stream<Item = StreamItem<T>> + Send>>)
where
    T: Send + 'static,
{
    let (tx, rx) = unbounded();
    let stream = unfold(rx, |rx| async move {
        rx.recv().await.ok().map(|v| (StreamItem::Value(v), rx))
    });
    (tx, Box::pin(stream))
}

#[cfg(all(
    feature = "runtime-wasm",
    not(feature = "runtime-tokio"),
    not(feature = "runtime-async-std"),
    not(feature = "runtime-smol")
))]
#[wasm_bindgen_test]
async fn test_debounce_basic() {
    // Arrange
    let timer = WasmTimer;
    let (tx, stream) = test_channel::<WasmTimestamped<Person>>();
    let mut debounced = stream.debounce(Duration::from_millis(100));

    // Act
    tx.try_send(WasmTimestamped::new(person_alice(), timer.now()))
        .unwrap();

    sleep(Duration::from_millis(150)).await;

    // Assert
    assert_eq!(
        *unwrap_stream(&mut debounced, 200).await.unwrap().value(),
        person_alice()
    );
}

#[cfg(all(
    feature = "runtime-wasm",
    not(feature = "runtime-tokio"),
    not(feature = "runtime-async-std"),
    not(feature = "runtime-smol")
))]
#[wasm_bindgen_test]
async fn test_delay_basic() {
    // Arrange
    let timer = WasmTimer;
    let (tx, stream) = test_channel::<WasmTimestamped<Person>>();
    let mut delayed = stream.delay(Duration::from_millis(100));

    // Act
    tx.try_send(WasmTimestamped::new(person_alice(), timer.now()))
        .unwrap();

    sleep(Duration::from_millis(150)).await;

    // Assert
    assert_eq!(
        *unwrap_stream(&mut delayed, 200).await.unwrap().value(),
        person_alice()
    );
}

#[cfg(all(
    feature = "runtime-wasm",
    not(feature = "runtime-tokio"),
    not(feature = "runtime-async-std"),
    not(feature = "runtime-smol")
))]
#[wasm_bindgen_test]
async fn test_sample_basic() {
    // Arrange
    let timer = WasmTimer;
    let (tx, stream) = test_channel::<WasmTimestamped<Person>>();
    let mut sampled = stream.sample(Duration::from_millis(100));

    // Act
    tx.try_send(WasmTimestamped::new(person_alice(), timer.now()))
        .unwrap();

    sleep(Duration::from_millis(150)).await;

    // Assert
    assert_eq!(
        *unwrap_stream(&mut sampled, 200).await.unwrap().value(),
        person_alice()
    );
}

#[wasm_bindgen_test]
async fn test_task_cancellation_on_drop() {
    // Arrange
    let (tx, rx) = oneshot::channel();

    // Act
    let task = FluxionTask::spawn(|cancel| async move {
        cancel.cancelled().await;
        let _ = tx.send(());
    });

    drop(task);

    // Assert
    assert!(rx.await.is_ok());
}

#[wasm_bindgen_test]
async fn test_task_manual_cancel() {
    // Arrange
    let (tx, rx) = oneshot::channel();

    // Act
    let task = FluxionTask::spawn(|cancel| async move {
        cancel.cancelled().await;
        let _ = tx.send(());
    });

    // Assert
    assert!(!task.is_cancelled());

    // Act
    task.cancel();

    // Assert
    assert!(task.is_cancelled());
    assert!(rx.await.is_ok());
}

#[cfg(all(
    feature = "runtime-wasm",
    not(feature = "runtime-tokio"),
    not(feature = "runtime-async-std"),
    not(feature = "runtime-smol")
))]
#[wasm_bindgen_test]
async fn test_throttle_basic() {
    // Arrange
    let timer = WasmTimer;
    let (tx, stream) = test_channel::<WasmTimestamped<Person>>();
    let mut throttled = stream.throttle(Duration::from_millis(100));

    // Act
    tx.try_send(WasmTimestamped::new(person_alice(), timer.now()))
        .unwrap();

    sleep(Duration::from_millis(50)).await;

    // Assert
    assert_eq!(
        *unwrap_stream(&mut throttled, 200).await.unwrap().value(),
        person_alice()
    );
}

#[cfg(all(
    feature = "runtime-wasm",
    not(feature = "runtime-tokio"),
    not(feature = "runtime-async-std"),
    not(feature = "runtime-smol")
))]
#[wasm_bindgen_test]
async fn test_timeout_basic() {
    // Arrange
    let timer = WasmTimer;
    let (tx, stream) = test_channel::<WasmTimestamped<Person>>();
    let mut timed = stream.timeout(Duration::from_millis(200));

    // Act
    tx.try_send(WasmTimestamped::new(person_alice(), timer.now()))
        .unwrap();

    sleep(Duration::from_millis(50)).await;

    // Assert
    assert_eq!(
        *unwrap_stream(&mut timed, 200).await.unwrap().value(),
        person_alice()
    );
}

#[cfg(all(
    feature = "runtime-wasm",
    not(feature = "runtime-tokio"),
    not(feature = "runtime-async-std"),
    not(feature = "runtime-smol")
))]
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

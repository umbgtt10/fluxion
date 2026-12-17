// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use async_channel::{Sender, unbounded};
use async_io::Timer as AsyncIoTimer;
use async_std::task::spawn;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::runtime::fluxion_task::FluxionTask;
use fluxion_rx::runtime::impls::async_std::async_std_timer::AsyncStdTimer;
use fluxion_rx::runtime::timer::Timer;
use fluxion_rx::time::async_std_timestamped::AsyncStdTimestamped;
use fluxion_rx::time::debounce::debounce_ext::DebounceExt;
use fluxion_rx::time::delay::delay_ext::DelayExt;
use fluxion_rx::time::sample::sample_ext::SampleExt;
use fluxion_rx::time::throttle::throttle_ext::ThrottleExt;
use fluxion_rx::time::timeout::timeout_ext::TimeoutExt;
use futures::StreamExt;
use futures::channel::oneshot;
use futures::stream::{Stream, unfold};
use std::pin::Pin;
use std::time::Duration;

// Simple test data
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
    Sender<T>,
    Pin<Box<dyn Stream<Item = StreamItem<T>> + Send + Sync>>,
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

#[async_std::test]
async fn test_debounce_across_threads() {
    // Arrange
    let timer = AsyncStdTimer;
    let (tx, stream) = test_channel::<AsyncStdTimestamped<Person>>();

    let handle = spawn(async move {
        let mut debounced = stream.debounce(Duration::from_millis(100));
        unwrap_stream(&mut debounced, 200).await
    });

    // Act
    tx.try_send(AsyncStdTimestamped::new(person_alice(), timer.now()))
        .unwrap();
    drop(tx);

    // Assert
    let result = handle.await;
    assert_eq!(*result.unwrap().value(), person_alice());
}

#[async_std::test]
async fn test_debounce_basic() {
    // Arrange
    let timer = AsyncStdTimer;
    let (tx, stream) = test_channel::<AsyncStdTimestamped<Person>>();
    let mut debounced = stream.debounce(Duration::from_millis(100));

    // Act
    tx.try_send(AsyncStdTimestamped::new(person_alice(), timer.now()))
        .unwrap();

    AsyncIoTimer::after(Duration::from_millis(150)).await;

    // Assert
    let result = unwrap_stream(&mut debounced, 200).await;
    assert_eq!(*result.unwrap().value(), person_alice());
}

#[async_std::test]
async fn test_delay_across_threads() {
    // Arrange
    let timer = AsyncStdTimer;
    let (tx, stream) = test_channel::<AsyncStdTimestamped<Person>>();

    let handle = spawn(async move {
        use futures::StreamExt;
        let mut delayed = stream.delay(Duration::from_millis(50));
        delayed.next().await
    });

    // Act
    tx.try_send(AsyncStdTimestamped::new(person_alice(), timer.now()))
        .unwrap();
    drop(tx);

    // Assert
    let result = handle.await;
    assert_eq!(*result.unwrap().unwrap().value(), person_alice());
}

#[async_std::test]
async fn test_delay_basic() {
    // Arrange
    let timer = AsyncStdTimer;
    let (tx, stream) = test_channel::<AsyncStdTimestamped<Person>>();
    let mut delayed = stream.delay(Duration::from_millis(100));

    // Act
    let start = timer.now();
    tx.try_send(AsyncStdTimestamped::new(person_alice(), timer.now()))
        .unwrap();

    // Assert
    let result = unwrap_stream(&mut delayed, 200).await;
    let elapsed = timer.now().duration_since(start);

    assert_eq!(*result.unwrap().value(), person_alice());
    assert!(elapsed >= Duration::from_millis(100));
}

#[async_std::test]
async fn test_sample_across_threads() {
    // Arrange
    let timer = AsyncStdTimer;
    let (tx, stream) = test_channel::<AsyncStdTimestamped<Person>>();

    let handle = spawn(async move {
        let mut sampled = stream.sample(Duration::from_millis(100));
        unwrap_stream(&mut sampled, 200).await
    });

    // Act
    tx.try_send(AsyncStdTimestamped::new(person_alice(), timer.now()))
        .unwrap();

    AsyncIoTimer::after(Duration::from_millis(150)).await;
    drop(tx);

    // Assert
    let result = handle.await;
    assert_eq!(*result.unwrap().value(), person_alice());
}

#[async_std::test]
async fn test_sample_basic() {
    // Arrange
    let timer = AsyncStdTimer;
    let (tx, stream) = test_channel::<AsyncStdTimestamped<Person>>();
    let mut sampled = stream.sample(Duration::from_millis(100));

    // Act
    tx.try_send(AsyncStdTimestamped::new(person_alice(), timer.now()))
        .unwrap();

    AsyncIoTimer::after(Duration::from_millis(150)).await;

    // Assert
    let result = unwrap_stream(&mut sampled, 200).await;
    assert_eq!(*result.unwrap().value(), person_alice());
}

#[async_std::test]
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

#[async_std::test]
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

#[async_std::test]
async fn test_throttle_across_threads() {
    // Arrange
    let timer = AsyncStdTimer;
    let (tx, stream) = test_channel::<AsyncStdTimestamped<Person>>();

    let handle = spawn(async move {
        use futures::StreamExt;
        let mut throttled = stream.throttle(Duration::from_millis(100));
        throttled.next().await
    });

    // Act
    tx.try_send(AsyncStdTimestamped::new(person_alice(), timer.now()))
        .unwrap();
    drop(tx);

    // Assert
    let result = handle.await;
    assert_eq!(*result.unwrap().unwrap().value(), person_alice());
}

#[async_std::test]
async fn test_throttle_basic() {
    // Arrange
    let timer = AsyncStdTimer;
    let (tx, stream) = test_channel::<AsyncStdTimestamped<Person>>();
    let mut throttled = stream.throttle(Duration::from_millis(100));

    // Act
    tx.try_send(AsyncStdTimestamped::new(person_alice(), timer.now()))
        .unwrap();

    // Assert
    let result = unwrap_stream(&mut throttled, 200).await;
    assert_eq!(*result.unwrap().value(), person_alice());
}

#[async_std::test]
async fn test_timeout_across_threads() {
    // Arrange
    let timer = AsyncStdTimer;
    let (tx, stream) = test_channel::<AsyncStdTimestamped<Person>>();

    let handle = spawn(async move {
        let mut timed = stream.timeout(Duration::from_millis(200));
        timed.next().await
    });

    // Act
    tx.try_send(AsyncStdTimestamped::new(person_alice(), timer.now()))
        .unwrap();
    drop(tx);

    // Assert
    let result = handle.await;
    assert_eq!(*result.unwrap().unwrap().value(), person_alice());
}

#[async_std::test]
async fn test_timeout_basic() {
    // Arrange
    let timer = AsyncStdTimer;
    let (tx, stream) = test_channel::<AsyncStdTimestamped<Person>>();
    let mut timed = stream.timeout(Duration::from_millis(200));

    // Act
    tx.try_send(AsyncStdTimestamped::new(person_alice(), timer.now()))
        .unwrap();

    // Assert
    let result = unwrap_stream(&mut timed, 300).await;
    assert_eq!(*result.unwrap().value(), person_alice());
}

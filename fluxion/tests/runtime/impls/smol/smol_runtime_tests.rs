// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

#[cfg(not(feature = "runtime-async-std"))]
use async_channel::unbounded;
#[cfg(not(feature = "runtime-async-std"))]
use async_channel::Sender;
#[cfg(not(feature = "runtime-async-std"))]
use fluxion_core::fluxion_error::FluxionError;
#[cfg(not(feature = "runtime-async-std"))]
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::runtime::fluxion_task::FluxionTask;
#[cfg(not(feature = "runtime-async-std"))]
use fluxion_rx::runtime::impls::smol::smol_timer::SmolTimer;
#[cfg(not(feature = "runtime-async-std"))]
use fluxion_rx::runtime::timer::Timer;
#[cfg(not(feature = "runtime-async-std"))]
use fluxion_rx::time::debounce::debounce_ext::DebounceExt;
#[cfg(not(feature = "runtime-async-std"))]
use fluxion_rx::time::delay::delay_ext::DelayExt;
#[cfg(not(feature = "runtime-async-std"))]
use fluxion_rx::time::sample::sample_ext::SampleExt;
#[cfg(not(feature = "runtime-async-std"))]
use fluxion_rx::time::smol_timestamped::SmolTimestamped;
#[cfg(not(feature = "runtime-async-std"))]
use fluxion_rx::time::throttle::throttle_ext::ThrottleExt;
#[cfg(not(feature = "runtime-async-std"))]
use fluxion_rx::time::timeout::timeout_ext::TimeoutExt;
use futures::channel::oneshot;
#[cfg(not(feature = "runtime-async-std"))]
use futures::executor::block_on as futures_block_on;
#[cfg(not(feature = "runtime-async-std"))]
use futures::stream::unfold;
#[cfg(not(feature = "runtime-async-std"))]
use futures::stream::Stream;
#[cfg(not(feature = "runtime-async-std"))]
use futures::StreamExt;
use smol::block_on;
#[cfg(not(feature = "runtime-async-std"))]
use smol::Executor;
#[cfg(not(feature = "runtime-async-std"))]
use smol::Timer as TimerFuture;
#[cfg(not(feature = "runtime-async-std"))]
use std::pin::Pin;
#[cfg(not(feature = "runtime-async-std"))]
use std::time::Duration;
#[cfg(not(feature = "runtime-async-std"))]
use std::time::Instant;

#[cfg(not(feature = "runtime-async-std"))]
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Person {
    pub name: String,
    pub age: u32,
}

#[cfg(not(feature = "runtime-async-std"))]
pub fn person_alice() -> Person {
    Person {
        name: "Alice".to_string(),
        age: 30,
    }
}

#[cfg(not(feature = "runtime-async-std"))]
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

#[cfg(not(feature = "runtime-async-std"))]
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

#[cfg(not(feature = "runtime-async-std"))]
#[test]
fn test_debounce_smol_multi_threaded() {
    // Arrange
    let executor = Executor::new();
    futures_block_on(executor.run(async {
        let (tx, rx) = test_channel();
        let mut debounced = rx.debounce(Duration::from_millis(100));
        let timer = SmolTimer;

        // Act
        executor
            .spawn(async move {
                tx.try_send(SmolTimestamped::new(person_alice(), timer.now()))
                    .unwrap();
                TimerFuture::after(Duration::from_millis(10)).await;
                tx.try_send(SmolTimestamped::new(person_alice(), timer.now()))
                    .unwrap();
            })
            .detach();

        // Assert
        assert!(debounced.next().await.is_some());
    }));
}

#[cfg(not(feature = "runtime-async-std"))]
#[test]
fn test_debounce_smol_single_threaded() {
    block_on(async {
        // Arrange
        let (tx, rx) = test_channel();
        let mut debounced = rx.debounce(Duration::from_millis(100));
        let timer = SmolTimer;

        // Act
        tx.try_send(SmolTimestamped::new(person_alice(), timer.now()))
            .unwrap();
        TimerFuture::after(Duration::from_millis(10)).await;
        tx.try_send(SmolTimestamped::new(person_alice(), timer.now()))
            .unwrap();
        drop(tx);

        // Assert
        assert!(debounced.next().await.is_some());
    });
}

#[cfg(not(feature = "runtime-async-std"))]
#[test]
fn test_delay_smol_multi_threaded() {
    // Arrange
    let executor = Executor::new();
    futures_block_on(executor.run(async {
        let (tx, rx) = test_channel();
        let mut delayed = rx.delay(Duration::from_millis(50));
        let timer = SmolTimer;

        // Act
        executor
            .spawn(async move {
                tx.try_send(SmolTimestamped::new(person_alice(), timer.now()))
                    .unwrap();
            })
            .detach();

        let start = Instant::now();
        let result = delayed.next().await;
        let elapsed = start.elapsed();

        // Assert
        assert!(result.is_some());
        assert!(elapsed >= Duration::from_millis(40)); // Allow 10ms tolerance
    }));
}

#[cfg(not(feature = "runtime-async-std"))]
#[test]
fn test_delay_smol_single_threaded() {
    block_on(async {
        // Arrange
        let (tx, rx) = test_channel();
        let mut delayed = rx.delay(Duration::from_millis(50));
        let timer = SmolTimer;

        // Act
        tx.try_send(SmolTimestamped::new(person_alice(), timer.now()))
            .unwrap();
        drop(tx);

        let start = Instant::now();
        let result = delayed.next().await;
        let elapsed = start.elapsed();

        // Assert
        assert!(result.is_some());
        assert!(elapsed >= Duration::from_millis(40)); // Allow 10ms tolerance
    });
}

#[cfg(not(feature = "runtime-async-std"))]
#[test]
fn test_sample_smol_multi_threaded() {
    // Arrange
    let executor = Executor::new();
    futures_block_on(executor.run(async {
        let (tx, rx) = test_channel();
        let mut sampled = rx.sample(Duration::from_millis(50));
        let timer = SmolTimer;

        // Act
        executor
            .spawn(async move {
                for _ in 0..5 {
                    tx.try_send(SmolTimestamped::new(person_alice(), timer.now()))
                        .unwrap();
                    TimerFuture::after(Duration::from_millis(15)).await;
                }
            })
            .detach();

        // Assert
        assert!(sampled.next().await.is_some());
    }));
}

#[cfg(not(feature = "runtime-async-std"))]
#[test]
fn test_sample_smol_single_threaded() {
    block_on(async {
        // Arrange
        let (tx, rx) = test_channel();
        let mut sampled = rx.sample(Duration::from_millis(100));
        let timer = SmolTimer;

        // Act
        tx.try_send(SmolTimestamped::new(person_alice(), timer.now()))
            .unwrap();

        TimerFuture::after(Duration::from_millis(150)).await;

        // Assert
        assert!(sampled.next().await.is_some());
    });
}

#[test]
fn test_task_cancellation_on_drop() {
    // Arrange
    block_on(async {
        let (tx, rx) = oneshot::channel();

        // Act
        let task = FluxionTask::spawn(|cancel| async move {
            cancel.cancelled().await;
            let _ = tx.send(());
        });

        drop(task);

        // Assert
        assert!(rx.await.is_ok());
    });
}

#[test]
fn test_task_manual_cancel() {
    // Arrange
    block_on(async {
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
    });
}

#[cfg(not(feature = "runtime-async-std"))]
#[test]
fn test_throttle_smol_multi_threaded() {
    // Arrange
    let executor = Executor::new();
    futures_block_on(executor.run(async {
        let (tx, rx) = test_channel();
        let mut throttled = rx.throttle(Duration::from_millis(50));
        let timer = SmolTimer;

        // Act
        executor
            .spawn(async move {
                tx.try_send(SmolTimestamped::new(person_alice(), timer.now()))
                    .unwrap();
                // Wait for throttled result
                TimerFuture::after(Duration::from_millis(60)).await;
                tx.try_send(SmolTimestamped::new(person_alice(), timer.now()))
                    .unwrap();
            })
            .detach();

        // Assert
        assert!(throttled.next().await.is_some());
    }));
}

#[cfg(not(feature = "runtime-async-std"))]
#[test]
fn test_throttle_smol_single_threaded() {
    block_on(async {
        // Arrange
        let (tx, rx) = test_channel();
        let mut throttled = rx.throttle(Duration::from_millis(50));
        let timer = SmolTimer;

        // Act & Assert
        tx.try_send(SmolTimestamped::new(person_alice(), timer.now()))
            .unwrap();
        let result1 = throttled.next().await;
        assert!(result1.is_some());

        tx.try_send(SmolTimestamped::new(person_alice(), timer.now()))
            .unwrap();
        drop(tx);
    });
}

#[cfg(not(feature = "runtime-async-std"))]
#[test]
fn test_timeout_smol_multi_threaded() {
    // Arrange
    let executor = Executor::new();
    futures_block_on(executor.run(async {
        let (tx, rx) = test_channel();
        let mut timed = rx.timeout(Duration::from_millis(100));
        let timer = SmolTimer;

        // Act
        executor
            .spawn(async move {
                tx.try_send(SmolTimestamped::new(person_alice(), timer.now()))
                    .unwrap();
            })
            .detach();

        // Assert
        assert!(timed.next().await.is_some());
    }));
}

#[cfg(not(feature = "runtime-async-std"))]
#[test]
fn test_timeout_smol_single_threaded() {
    block_on(async {
        // Arrange
        let (tx, rx) = test_channel();
        let mut timed = rx.timeout(Duration::from_millis(100));
        let timer = SmolTimer;

        // Act
        tx.try_send(SmolTimestamped::new(person_alice(), timer.now()))
            .unwrap();

        // Assert
        assert!(timed.next().await.is_some());

        // Don't send anything, should timeout
        drop(tx);
    });
}

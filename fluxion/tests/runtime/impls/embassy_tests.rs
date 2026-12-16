// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use async_channel::{unbounded, Sender};
use core::pin::Pin;
use embassy_executor::Executor;
use embassy_time::{Duration as EmbassyDuration, Instant, MockDriver};
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::runtime::impls::embassy::{EmbassyInstant, EmbassyTimer};
use fluxion_rx::runtime::timer::Timer;
use fluxion_rx::time::debounce::debounce_ext::DebounceExt;
use fluxion_rx::time::delay::delay_ext::DelayExt;
use fluxion_rx::time::embassy_timestamped::EmbassyTimestamped;
use fluxion_rx::time::sample::sample_ext::SampleExt;
use fluxion_rx::time::throttle::throttle_ext::ThrottleExt;
use fluxion_rx::time::timeout::timeout_ext::TimeoutExt;
use futures::stream::{unfold, Stream};
use futures::{FutureExt, StreamExt};
use std::panic;
use std::time::Duration;

#[embassy_executor::task]
async fn debounce_task() {
    // Arrange
    MockDriver::get().reset();
    let timer = EmbassyTimer;
    let (tx, stream) = test_channel::<EmbassyTimestamped<Person>>();
    let mut debounced = stream.debounce(Duration::from_millis(100));

    // Act
    tx.try_send(EmbassyTimestamped::new(person_alice(), timer.now()))
        .unwrap();
    let before = debounced.next().now_or_never();
    MockDriver::get().advance(EmbassyDuration::from_millis(150));
    let result = unwrap_stream(&mut debounced).await;

    // Assert
    assert!(before.is_none());
    assert_eq!(result.unwrap().value, person_alice());

    panic!("Test passed - using panic to exit executor");
}

#[embassy_executor::task]
async fn delay_task() {
    // Arrange
    MockDriver::get().reset();
    let timer = EmbassyTimer;
    let (tx, stream) = test_channel::<EmbassyTimestamped<Person>>();
    let mut delayed = stream.delay(Duration::from_millis(100));

    // Act
    tx.try_send(EmbassyTimestamped::new(person_alice(), timer.now()))
        .unwrap();
    let before = delayed.next().now_or_never();
    MockDriver::get().advance(EmbassyDuration::from_millis(150));
    let result = unwrap_stream(&mut delayed).await;

    // Assert
    assert!(before.is_none());
    assert_eq!(result.unwrap().value, person_alice());

    panic!("Test passed - using panic to exit executor");
}

// Test data structures
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Person {
    pub name: String,
    pub age: u8,
}

pub fn person_alice() -> Person {
    Person {
        name: "Alice".to_string(),
        age: 30,
    }
}

pub fn person_bob() -> Person {
    Person {
        name: "Bob".to_string(),
        age: 35,
    }
}

#[embassy_executor::task]
async fn sample_task() {
    // Arrange
    MockDriver::get().reset();
    let timer = EmbassyTimer;
    let (tx, stream) = test_channel::<EmbassyTimestamped<Person>>();
    let mut sampled = stream.sample(Duration::from_millis(100));

    // Act
    tx.try_send(EmbassyTimestamped::new(person_alice(), timer.now()))
        .unwrap();
    let after_alice = sampled.next().now_or_never();
    MockDriver::get().advance(EmbassyDuration::from_millis(50));
    tx.try_send(EmbassyTimestamped::new(person_bob(), timer.now()))
        .unwrap();
    let after_bob = sampled.next().now_or_never();
    MockDriver::get().advance(EmbassyDuration::from_millis(100));
    let result = unwrap_stream(&mut sampled).await;

    // Assert
    assert!(after_alice.is_none());
    assert!(after_bob.is_none());
    assert_eq!(result.unwrap().value, person_bob());

    panic!("Test passed - using panic to exit executor");
}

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

#[embassy_executor::task]
async fn throttle_task() {
    // Arrange
    MockDriver::get().reset();
    let timer = EmbassyTimer;
    let (tx, stream) = test_channel::<EmbassyTimestamped<Person>>();
    let mut throttled = stream.throttle(Duration::from_millis(100));

    // Act & Assert
    tx.try_send(EmbassyTimestamped::new(person_alice(), timer.now()))
        .unwrap();

    let result = unwrap_stream(&mut throttled).await;
    assert_eq!(result.unwrap().value, person_alice());

    tx.try_send(EmbassyTimestamped::new(person_bob(), timer.now()))
        .unwrap();
    assert!(throttled.next().now_or_never().is_none());
    MockDriver::get().advance(EmbassyDuration::from_millis(150));

    tx.try_send(EmbassyTimestamped::new(person_bob(), timer.now()))
        .unwrap();

    let result = unwrap_stream(&mut throttled).await;
    assert_eq!(result.unwrap().value, person_bob());

    panic!("Test passed - using panic to exit executor");
}

#[embassy_executor::task]
async fn timeout_task() {
    // Arrange
    MockDriver::get().reset();
    let timer = EmbassyTimer;
    let (tx, stream) = test_channel::<EmbassyTimestamped<Person>>();
    let mut timed = stream.timeout(Duration::from_millis(100));

    // Act
    tx.try_send(EmbassyTimestamped::new(person_alice(), timer.now()))
        .unwrap();

    // Assert
    let result: StreamItem<EmbassyTimestamped<Person>> = timed.next().await.unwrap();
    assert!(matches!(result, StreamItem::Value(_)));
    if let StreamItem::Value(v) = result {
        assert_eq!(v.value, person_alice());
    }

    assert!(timed.next().now_or_never().is_none());
    MockDriver::get().advance(EmbassyDuration::from_millis(150));
    let timeout_result: StreamItem<EmbassyTimestamped<Person>> = timed.next().await.unwrap();
    assert!(matches!(timeout_result, StreamItem::Error(_)));

    panic!("Test passed - using panic to exit executor");
}

/// Unwrap a single item from the stream with a timeout
pub async fn unwrap_stream<T>(
    stream: &mut (impl Stream<Item = StreamItem<T>> + Unpin),
) -> Option<T> {
    match stream.next().await {
        Some(StreamItem::Value(v)) => Some(v),
        Some(StreamItem::Error(_)) => None,
        None => None,
    }
}

#[test]
fn from_embassy_then_into_embassy_returns_the_instant() {
    // Arrange
    let instant = Instant::from_ticks(42);

    // Act
    let round_trip = EmbassyInstant::from_embassy(instant).into_embassy();

    // Assert
    assert_eq!(round_trip, instant);
}

#[test]
fn test_debounce_basic() {
    // Arrange & Act
    let result = panic::catch_unwind(|| {
        let executor = Box::leak(Box::new(Executor::new()));
        executor.run(|spawner| {
            spawner.must_spawn(debounce_task());
        });
    });

    // Assert
    assert!(result.is_err(), "Expected test to panic to exit executor");
    let Err(e) = result;
    if let Some(msg) = e.downcast_ref::<&str>() {
        assert!(msg.contains("Test passed"), "Unexpected panic: {}", msg);
    } else if let Some(msg) = e.downcast_ref::<String>() {
        assert!(msg.contains("Test passed"), "Unexpected panic: {}", msg);
    } else {
        panic!("Test panicked unexpectedly");
    }
}

#[test]
fn test_delay_basic() {
    // Arrange & Act
    let result = panic::catch_unwind(|| {
        let executor = Box::leak(Box::new(Executor::new()));
        executor.run(|spawner| {
            spawner.must_spawn(delay_task());
        });
    });

    // Assert
    assert!(result.is_err(), "Expected test to panic to exit executor");
    let Err(err) = result;
    if let Some(msg) = err.downcast_ref::<&str>() {
        assert!(
            msg.contains("Test passed"),
            "Expected 'Test passed' panic message, got: {}",
            msg
        );
    } else if let Some(msg) = err.downcast_ref::<String>() {
        assert!(
            msg.contains("Test passed"),
            "Expected 'Test passed' panic message, got: {}",
            msg
        );
    } else {
        panic!("Unexpected panic payload");
    }
}

#[test]
fn test_sample_basic() {
    // Arrange & Act
    let result = panic::catch_unwind(|| {
        let executor = Box::leak(Box::new(Executor::new()));
        executor.run(|spawner| {
            spawner.must_spawn(sample_task());
        });
    });

    // Assert
    assert!(result.is_err(), "Expected test to panic to exit executor");
    let Err(err) = result;
    if let Some(msg) = err.downcast_ref::<&str>() {
        assert!(
            msg.contains("Test passed"),
            "Expected 'Test passed' panic message, got: {}",
            msg
        );
    } else if let Some(msg) = err.downcast_ref::<String>() {
        assert!(
            msg.contains("Test passed"),
            "Expected 'Test passed' panic message, got: {}",
            msg
        );
    } else {
        panic!("Unexpected panic payload");
    }
}

/// Test basic throttle functionality with Embassy timer.
/// Runs on Embassy executor with nightly Rust.
#[test]
fn test_throttle_basic() {
    // Arrange & Act
    let result = panic::catch_unwind(|| {
        let executor = Box::leak(Box::new(Executor::new()));
        executor.run(|spawner| {
            spawner.must_spawn(throttle_task());
        });
    });

    // Assert
    assert!(result.is_err(), "Expected test to panic to exit executor");
    let Err(err) = result;
    if let Some(msg) = err.downcast_ref::<&str>() {
        assert!(
            msg.contains("Test passed"),
            "Expected 'Test passed' panic message, got: {}",
            msg
        );
    } else if let Some(msg) = err.downcast_ref::<String>() {
        assert!(
            msg.contains("Test passed"),
            "Expected 'Test passed' panic message, got: {}",
            msg
        );
    } else {
        panic!("Unexpected panic payload");
    }
}

#[test]
fn test_timeout_basic() {
    // Arrange & Act
    let result = panic::catch_unwind(|| {
        let executor = Box::leak(Box::new(Executor::new()));
        executor.run(|spawner| {
            spawner.must_spawn(timeout_task());
        });
    });

    // Assert
    let Err(e) = result;
    if let Some(msg) = e.downcast_ref::<&str>() {
        assert!(msg.contains("Test passed"), "Unexpected panic: {}", msg);
    } else if let Some(msg) = e.downcast_ref::<String>() {
        assert!(msg.contains("Test passed"), "Unexpected panic: {}", msg);
    } else {
        panic!("Test panicked unexpectedly");
    }
}

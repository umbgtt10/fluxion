// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::embassy::time::helpers::{person_alice, test_channel, Person};
use embassy_executor::Executor;
use embassy_time::Duration as EmbassyDuration;
use embassy_time::MockDriver;
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::runtime::impls::embassy::EmbassyTimer;
use fluxion_rx::runtime::timer::Timer;
use fluxion_rx::time::embassy_timestamped::EmbassyTimestamped;
use fluxion_rx::time::timeout::timeout_ext::TimeoutExt;
use futures::FutureExt;
use futures::StreamExt;
use std::panic;
use std::time::Duration;

#[embassy_executor::task]
async fn test_impl() {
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

#[test]
fn test_timeout_basic() {
    // Arrange & Act
    let result = panic::catch_unwind(|| {
        let executor = Box::leak(Box::new(Executor::new()));
        executor.run(|spawner| {
            spawner.must_spawn(test_impl());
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

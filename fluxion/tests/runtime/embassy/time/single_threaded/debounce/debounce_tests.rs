// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::embassy::time::helpers::{person_alice, test_channel, unwrap_stream, Person};
use embassy_executor::Executor;
use embassy_time::Duration as EmbassyDuration;
use embassy_time::MockDriver;
use fluxion_rx::runtime::impls::embassy::EmbassyTimer;
use fluxion_rx::runtime::timer::Timer;
use fluxion_rx::time::debounce::debounce_ext::DebounceExt;
use fluxion_rx::time::embassy_timestamped::EmbassyTimestamped;
use futures::FutureExt;
use futures::StreamExt;
use std::panic;
use std::time::Duration;

#[embassy_executor::task]
async fn run_test() {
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

#[test]
fn test_debounce_basic() {
    // Arrange & Act
    let result = panic::catch_unwind(|| {
        let executor = Box::leak(Box::new(Executor::new()));
        executor.run(|spawner| {
            spawner.must_spawn(run_test());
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

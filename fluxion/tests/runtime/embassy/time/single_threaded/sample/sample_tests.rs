// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::embassy::time::helpers::{
    person_alice, person_bob, test_channel, unwrap_stream, Person,
};
use embassy_executor::Executor;
use embassy_time::Duration as EmbassyDuration;
use embassy_time::MockDriver;
use fluxion_rx::runtime::impls::embassy::EmbassyTimer;
use fluxion_rx::runtime::timer::Timer;
use fluxion_rx::time::embassy_timestamped::EmbassyTimestamped;
use fluxion_rx::time::sample::sample_ext::SampleExt;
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

#[test]
fn test_sample_basic() {
    // Arrange & Act
    let result = panic::catch_unwind(|| {
        let executor = Box::leak(Box::new(Executor::new()));
        executor.run(|spawner| {
            spawner.must_spawn(test_impl());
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

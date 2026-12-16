// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::wasm::time::helpers::{person_alice, test_channel, unwrap_stream, Person};
use fluxion_rx::runtime::impls::wasm::WasmTimer;
use fluxion_rx::runtime::timer::Timer;
use fluxion_rx::time::throttle::throttle_ext::ThrottleExt;
use fluxion_rx::time::wasm_timestamped::WasmTimestamped;
use gloo_timers::future::sleep;
use std::time::Duration;
use wasm_bindgen_test::*;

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
        unwrap_stream(&mut throttled, 200).await.unwrap().value,
        person_alice()
    );
}

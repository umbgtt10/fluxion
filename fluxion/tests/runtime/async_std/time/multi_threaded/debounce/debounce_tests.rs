// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::async_std::time::helpers::{person_alice, test_channel, unwrap_stream, Person};
use async_std::task::spawn;
use fluxion_rx::runtime::impls::async_std::AsyncStdTimer;
use fluxion_rx::runtime::timer::Timer;
use fluxion_rx::time::async_std_timestamped::AsyncStdTimestamped;
use fluxion_rx::time::debounce::debounce_ext::DebounceExt;
use std::time::Duration;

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
    assert_eq!(result.unwrap().value, person_alice());
}

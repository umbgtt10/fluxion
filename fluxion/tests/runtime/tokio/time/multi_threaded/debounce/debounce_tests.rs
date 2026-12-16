// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_rx::runtime::impls::tokio::TokioTimer;
use fluxion_rx::runtime::timer::Timer;
use fluxion_rx::time::debounce::debounce_ext::DebounceExt;
use fluxion_rx::time::tokio_timestamped::TokioTimestamped;
use fluxion_test_utils::{
    helpers::{test_channel, unwrap_stream},
    test_data::{person_alice, TestData},
};
use std::time::Duration;
use tokio::spawn;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_debounce_across_threads() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();

    let handle = spawn(async move {
        let mut debounced = stream.debounce(Duration::from_millis(100));
        unwrap_stream(&mut debounced, 200).await
    });

    // Act
    tx.unbounded_send(TokioTimestamped::new(person_alice(), timer.now()))?;
    drop(tx);

    // Assert
    assert_eq!(handle.await.unwrap().unwrap().value, person_alice());

    Ok(())
}

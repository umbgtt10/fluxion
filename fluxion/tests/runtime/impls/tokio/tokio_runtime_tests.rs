// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

#[cfg(all(not(feature = "runtime-async-std"), not(feature = "runtime-smol")))]
use anyhow::Result;
use fluxion_rx::runtime::fluxion_task::FluxionTask;
#[cfg(all(not(feature = "runtime-async-std"), not(feature = "runtime-smol")))]
use fluxion_rx::runtime::impls::tokio::tokio_timer::TokioTimer;
#[cfg(all(not(feature = "runtime-async-std"), not(feature = "runtime-smol")))]
use fluxion_rx::runtime::timer::Timer;
#[cfg(all(not(feature = "runtime-async-std"), not(feature = "runtime-smol")))]
use fluxion_rx::time::debounce::debounce_ext::DebounceExt;
#[cfg(all(not(feature = "runtime-async-std"), not(feature = "runtime-smol")))]
use fluxion_rx::time::delay::delay_ext::DelayExt;
#[cfg(all(not(feature = "runtime-async-std"), not(feature = "runtime-smol")))]
use fluxion_rx::time::tokio_timestamped::TokioTimestamped;
#[cfg(all(not(feature = "runtime-async-std"), not(feature = "runtime-smol")))]
use fluxion_test_utils::helpers::test_channel;
#[cfg(all(not(feature = "runtime-async-std"), not(feature = "runtime-smol")))]
use fluxion_test_utils::test_data::person_alice;
#[cfg(all(not(feature = "runtime-async-std"), not(feature = "runtime-smol")))]
use fluxion_test_utils::test_data::TestData;
#[cfg(all(not(feature = "runtime-async-std"), not(feature = "runtime-smol")))]
use fluxion_test_utils::test_stream_ext::TestStreamExt;
use futures::channel::oneshot;
#[cfg(all(not(feature = "runtime-async-std"), not(feature = "runtime-smol")))]
use futures::StreamExt;
#[cfg(all(not(feature = "runtime-async-std"), not(feature = "runtime-smol")))]
use std::time::Duration;
#[cfg(all(not(feature = "runtime-async-std"), not(feature = "runtime-smol")))]
use tokio::spawn;

#[cfg(all(not(feature = "runtime-async-std"), not(feature = "runtime-smol")))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_debounce_across_threads() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();

    let handle = spawn(async move {
        let mut debounced = stream.debounce(Duration::from_millis(100));
        debounced.unwrap_next(200).await
    });

    // Act
    tx.unbounded_send(TokioTimestamped::new(person_alice(), timer.now()))?;
    drop(tx);

    // Assert
    assert_eq!(*handle.await.unwrap().unwrap().value(), person_alice());

    Ok(())
}

#[cfg(all(not(feature = "runtime-async-std"), not(feature = "runtime-smol")))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_delay_across_threads() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    let (tx, stream) = test_channel::<TokioTimestamped<TestData>>();

    let handle = spawn(async move {
        let mut delayed = stream.delay(Duration::from_millis(50));
        delayed.next().await
    });

    // Act
    tx.unbounded_send(TokioTimestamped::new(person_alice(), timer.now()))?;
    drop(tx);

    // Assert
    assert_eq!(
        *handle.await.unwrap().unwrap().unwrap().value(),
        person_alice()
    );

    Ok(())
}

#[tokio::test]
async fn test_task_cancellation_on_drop() {
    // Arrange
    let (tx, rx) = oneshot::channel();
    let task = FluxionTask::spawn(|cancel| async move {
        cancel.cancelled().await;
        let _ = tx.send(());
    });

    // Act
    drop(task);

    // Assert
    assert!(rx.await.is_ok());
}

#[tokio::test]
async fn test_task_manual_cancel() {
    // Arrange
    let (tx, rx) = oneshot::channel();
    let task = FluxionTask::spawn(|cancel| async move {
        cancel.cancelled().await;
        let _ = tx.send(());
    });

    // Act
    assert!(!task.is_cancelled());
    task.cancel();

    // Assert
    assert!(task.is_cancelled());
    assert!(rx.await.is_ok());
}

// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use async_channel::bounded;
use fluxion_rx::exec::subscribe_latest::subscribe_latest_context::SubscribeLatestContext;
use fluxion_rx::runtime::fluxion_task::FluxionTask;
use futures::FutureExt;
use std::pin::pin;

#[tokio::test]
async fn abandon_processing_with_an_item_queued_goes_idle() {
    // Arrange
    let context = SubscribeLatestContext::default();
    context.enqueue_and_try_start_processing(1).await;
    context.enqueue_and_try_start_processing(2).await;

    // Act
    context.abandon_processing().await;

    // Assert
    assert!(
        context
            .wait_for_processing_complete()
            .now_or_never()
            .is_some()
    );
    assert!(context.enqueue_and_try_start_processing(3).await);
    assert_eq!(context.get_item().await, Some(3));
}

#[tokio::test]
async fn enqueue_and_try_start_processing_idle_context_starts_processing() {
    // Arrange
    let context = SubscribeLatestContext::default();

    // Act
    let started = context.enqueue_and_try_start_processing(1).await;

    // Assert
    assert!(started);
}

#[tokio::test]
async fn enqueue_and_try_start_processing_while_processing_keeps_only_the_latest() {
    // Arrange
    let context = SubscribeLatestContext::default();
    context.enqueue_and_try_start_processing(1).await;

    // Act
    let started = context.enqueue_and_try_start_processing(2).await;

    // Assert
    assert!(!started);
    assert_eq!(context.get_item().await, Some(2));
}

#[tokio::test]
async fn finish_processing_and_check_for_next_item_waiting_returns_true() {
    // Arrange
    let context = SubscribeLatestContext::default();
    context.enqueue_and_try_start_processing(1).await;
    context.get_item().await;
    context.enqueue_and_try_start_processing(2).await;

    // Act
    let more = context.finish_processing_and_check_for_next().await;

    // Assert
    assert!(more);
    assert_eq!(context.get_item().await, Some(2));
}

#[tokio::test]
async fn finish_processing_and_check_for_next_nothing_waiting_goes_idle() {
    // Arrange
    let context = SubscribeLatestContext::default();
    context.enqueue_and_try_start_processing(1).await;
    context.get_item().await;

    // Act
    let more = context.finish_processing_and_check_for_next().await;

    // Assert
    assert!(!more);
    assert!(context.enqueue_and_try_start_processing(2).await);
}

#[tokio::test]
async fn get_item_after_the_item_was_taken_returns_none_and_goes_idle() {
    // Arrange
    let context = SubscribeLatestContext::default();
    context.enqueue_and_try_start_processing(1).await;
    context.get_item().await;

    // Act
    let item = context.get_item().await;

    // Assert
    assert_eq!(item, None);
    assert!(
        context
            .wait_for_processing_complete()
            .now_or_never()
            .is_some()
    );
}

#[tokio::test]
async fn notify_task_complete_after_going_idle_releases_the_waiter() {
    // Arrange
    let context = SubscribeLatestContext::default();
    context.enqueue_and_try_start_processing(1).await;
    context.get_item().await;
    let mut waiter = pin!(context.wait_for_processing_complete());
    let waiting = (&mut waiter).now_or_never().is_none();
    context.finish_processing_and_check_for_next().await;

    // Act
    context.notify_task_complete();

    // Assert
    assert!(waiting);
    assert!(waiter.now_or_never().is_some());
}

#[tokio::test]
async fn set_task_then_drop_cancels_the_task() {
    // Arrange
    let context = SubscribeLatestContext::<i32>::default();
    let (cancelled_tx, cancelled_rx) = bounded(1);
    let task = FluxionTask::spawn(|cancel| async move {
        cancel.cancelled().await;
        let _ = cancelled_tx.send(()).await;
    });
    context.set_task(task).await;

    // Act
    drop(context);

    // Assert
    assert_eq!(cancelled_rx.recv().await, Ok(()));
}

#[tokio::test]
async fn wait_for_processing_complete_idle_context_returns_at_once() {
    // Arrange
    let context = SubscribeLatestContext::<i32>::default();

    // Act
    let done = context.wait_for_processing_complete().now_or_never();

    // Assert
    assert!(done.is_some());
}

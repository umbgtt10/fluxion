// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use fluxion_rx::runtime::fluxion_task::FluxionTask;
use futures::channel::oneshot;
use smol::block_on;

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

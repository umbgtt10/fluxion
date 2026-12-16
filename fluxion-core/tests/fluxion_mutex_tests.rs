// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use fluxion_core::fluxion_mutex::FluxionMutex;
use std::sync::Arc;

#[test]
fn test_fluxion_mutex_lock_reads_value() {
    // Arrange
    let mutex = FluxionMutex::new(42);

    // Act
    let value = *mutex.lock();

    // Assert
    assert_eq!(value, 42);
}

#[test]
fn test_fluxion_mutex_lock_shared_through_arc() {
    // Arrange
    let mutex = Arc::new(FluxionMutex::new(0));
    let writer = Arc::clone(&mutex);

    // Act
    *writer.lock() += 5;

    // Assert
    assert_eq!(*mutex.lock(), 5);
}

#[test]
fn test_fluxion_mutex_lock_writes_value() {
    // Arrange
    let mutex = FluxionMutex::new(vec![1]);

    // Act
    mutex.lock().push(2);

    // Assert
    assert_eq!(*mutex.lock(), vec![1, 2]);
}

// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use fluxion_core::fluxion_mutex::FluxionMutex;
use fluxion_rx::stream::merge_with::deferred_apply::DeferredApply;

#[test]
fn apply_closure_updates_state_and_returns_its_result() {
    // Arrange
    let state = FluxionMutex::new(10);
    let update: Box<dyn DeferredApply<i32, i32>> = Box::new(|state: &FluxionMutex<i32>| {
        let mut total = state.lock();
        *total += 5;
        *total
    });

    // Act
    let result = update.apply(&state);

    // Assert
    assert_eq!(result, 15);
    assert_eq!(*state.lock(), 15);
}

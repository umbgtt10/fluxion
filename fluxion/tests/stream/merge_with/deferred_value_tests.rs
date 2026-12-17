// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use fluxion_core::fluxion_mutex::FluxionMutex;
use fluxion_rx::stream::merge_with::deferred_value::DeferredValue;
use fluxion_test_utils::sequenced::Sequenced;
use std::cmp::Ordering;

fn constant(value: i32, timestamp: u64) -> DeferredValue<i32, Sequenced<i32>> {
    DeferredValue::new(timestamp, Box::new(move |_: &FluxionMutex<i32>| value))
}

#[test]
fn cmp_earlier_timestamp_with_larger_value_orders_first() {
    // Arrange
    let earlier = constant(9, 3);

    // Act
    let later = constant(1, 7);

    // Assert
    assert_eq!(earlier.cmp(&later), Ordering::Less);
    assert_eq!(earlier.partial_cmp(&later), Some(Ordering::Less));
}

#[test]
fn eq_same_timestamp_different_values_is_equal() {
    // Arrange
    let first = constant(1, 4);

    // Act
    let second = constant(2, 4);

    // Assert
    assert!(first == second);
}

#[test]
fn resolve_update_runs_and_result_carries_the_timestamp() {
    // Arrange
    let state = FluxionMutex::new(1);
    let value = DeferredValue::<i32, Sequenced<i32>>::new(
        3,
        Box::new(|state: &FluxionMutex<i32>| {
            let mut total = state.lock();
            *total += 1;
            *total
        }),
    );

    // Act
    let item = value.resolve(&state);

    // Assert
    assert_eq!(item, Sequenced::with_timestamp(2, 3));
    assert_eq!(*state.lock(), 2);
}

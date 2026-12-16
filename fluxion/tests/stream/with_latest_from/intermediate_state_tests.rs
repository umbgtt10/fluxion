// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use fluxion_rx::stream::with_latest_from::intermediate_state::IntermediateState;

#[test]
fn get_values_some_streams_filled_returns_them_in_stream_order() {
    // Arrange
    let mut state = IntermediateState::new(3);
    state.insert(2, 30);
    state.insert(0, 10);

    // Act
    let values = state.get_values();

    // Assert
    assert_eq!(values, vec![10, 30]);
}

#[test]
fn insert_index_out_of_range_is_ignored() {
    // Arrange
    let mut state = IntermediateState::new(1);

    // Act
    state.insert(1, 5);

    // Assert
    assert_eq!(state.get_values(), Vec::<i32>::new());
    assert!(!state.is_complete());
}

#[test]
fn insert_same_index_twice_keeps_the_latest() {
    // Arrange
    let mut state = IntermediateState::new(1);
    state.insert(0, 1);

    // Act
    state.insert(0, 2);

    // Assert
    assert_eq!(state.get_values(), vec![2]);
}

#[test]
fn is_complete_every_stream_filled_returns_true() {
    // Arrange
    let mut state = IntermediateState::new(2);

    // Act
    state.insert(0, 1);
    state.insert(1, 2);

    // Assert
    assert!(state.is_complete());
}

#[test]
fn is_complete_one_stream_missing_returns_false() {
    // Arrange
    let mut state = IntermediateState::new(2);

    // Act
    state.insert(0, 1);

    // Assert
    assert!(!state.is_complete());
}

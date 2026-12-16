// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use fluxion_rx::stream::combine_latest::intermediate_state::IntermediateState;
use fluxion_test_utils::sequenced::Sequenced;
use fluxion_test_utils::test_data::TestData;

#[test]
fn insert_after_completion_replaces_the_streams_value() {
    // Arrange
    let mut state = IntermediateState::new(2);
    state.insert(0, Sequenced::with_timestamp(TestData::person_alice(), 1));
    state.insert(1, Sequenced::with_timestamp(TestData::person_bob(), 2));

    // Act
    state.insert(0, Sequenced::with_timestamp(TestData::person_charlie(), 3));

    // Assert
    assert_eq!(
        state.get_ordered_values(),
        &vec![
            Sequenced::with_timestamp(TestData::person_charlie(), 3),
            Sequenced::with_timestamp(TestData::person_bob(), 2),
        ]
    );
    assert_eq!(state.last_timestamp(), Some(3));
}

#[test]
fn insert_into_every_stream_completes_in_stream_order() {
    // Arrange
    let mut state = IntermediateState::new(2);

    // Act
    state.insert(1, Sequenced::with_timestamp(TestData::person_bob(), 2));
    state.insert(0, Sequenced::with_timestamp(TestData::person_alice(), 1));

    // Assert
    assert!(state.is_complete());
    assert_eq!(
        state.get_ordered_values(),
        &vec![
            Sequenced::with_timestamp(TestData::person_alice(), 1),
            Sequenced::with_timestamp(TestData::person_bob(), 2),
        ]
    );
    assert_eq!(state.last_timestamp(), Some(1));
}

#[test]
fn insert_into_one_of_two_streams_stays_incomplete() {
    // Arrange
    let mut state = IntermediateState::new(2);

    // Act
    state.insert(0, Sequenced::with_timestamp(TestData::person_alice(), 1));

    // Assert
    assert!(!state.is_complete());
    assert!(state.get_ordered_values().is_empty());
    assert_eq!(state.last_timestamp(), Some(1));
}

#[test]
fn new_with_two_streams_holds_nothing() {
    // Arrange & Act
    let state = IntermediateState::<Sequenced<TestData>>::new(2);

    // Assert
    assert!(!state.is_complete());
    assert!(state.get_ordered_values().is_empty());
    assert_eq!(state.last_timestamp(), None);
}

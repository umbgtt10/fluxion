// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::timestamped::Timestamped;
use fluxion_rx::stream::combined_state::CombinedState;
use fluxion_rx::stream::with_previous::WithPrevious;
use std::cmp::Ordering;

#[test]
fn cmp_earlier_timestamp_with_larger_values_orders_first() {
    // Arrange
    let earlier = CombinedState::new(vec![(9, 1_u64)], 1_u64);

    // Act
    let later = CombinedState::new(vec![(1, 2_u64)], 2_u64);

    // Assert
    assert_eq!(earlier.cmp(&later), Ordering::Less);
    assert_eq!(earlier.partial_cmp(&later), Some(Ordering::Less));
}

#[test]
fn cmp_same_timestamp_orders_by_values() {
    // Arrange
    let smaller = CombinedState::new(vec![(1, 5_u64)], 5_u64);

    // Act
    let larger = CombinedState::new(vec![(2, 5_u64)], 5_u64);

    // Assert
    assert_eq!(smaller.cmp(&larger), Ordering::Less);
}

#[test]
fn test_combined_state_clone() {
    // Arrange
    let state = CombinedState::new(vec![(vec![1, 2], 99u64), (vec![3, 4], 99u64)], 99u64);

    // Act
    let cloned = state.clone();

    // Assert
    assert_eq!(state, cloned);
}

#[test]
fn test_combined_state_debug() {
    // Arrange
    let state = CombinedState::new(vec![(1, 50u64), (2, 50u64), (3, 50u64)], 50u64);

    // Act
    let debug_str = format!("{:?}", state);

    // Assert
    assert!(debug_str.contains("state"));
    assert!(debug_str.contains("timestamp"));
}

#[test]
fn test_combined_state_is_empty_false() {
    // Arrange
    let state = CombinedState::new(vec![(1, 0u64)], 0u64);

    // Act & Assert
    assert!(!state.is_empty());
}

#[test]
fn test_combined_state_is_empty_true() {
    // Arrange
    let state: CombinedState<String, u64> = CombinedState::new(vec![], 0);

    // Act & Assert
    assert!(state.is_empty());
}

#[test]
fn test_combined_state_large_vector() {
    // Arrange
    let large_vec: Vec<i32> = (0..1000).collect();
    let pairs: Vec<(i32, u64)> = large_vec.iter().map(|&v| (v, 0u64)).collect();

    // Act
    let state = CombinedState::new(pairs, 0u64);

    // Assert
    assert_eq!(state.len(), 1000);
    assert_eq!(state.values(), large_vec);
}

#[test]
fn test_combined_state_len() {
    // Arrange
    let state = CombinedState::new(vec![(10, 1u64), (20, 1u64), (30, 1u64), (40, 1u64)], 1u64);

    // Act & Assert
    assert_eq!(state.len(), 4);
}

#[test]
fn test_combined_state_len_empty() {
    // Arrange
    let state: CombinedState<i32, u64> = CombinedState::new(vec![], 0);

    // Act & Assert
    assert_eq!(state.len(), 0);
}

#[test]
fn test_combined_state_mutation_through_with_previous() {
    // Arrange
    let initial = CombinedState::new(vec![(1, 10u64), (2, 10u64), (3, 10u64)], 10u64);
    let updated = CombinedState::new(vec![(4, 20u64), (5, 20u64), (6, 20u64)], 20u64);

    let wp = WithPrevious::new(Some(initial), updated.clone());

    // Act
    let inner = wp.into_inner();

    // Assert
    assert_eq!(inner, updated);
}

#[test]
fn test_combined_state_new() {
    // Arrange
    let state = CombinedState::new(vec![(1, 100u64), (2, 100u64), (3, 100u64)], 100u64);

    // Act & Assert
    assert_eq!(state.values(), vec![1, 2, 3]);
    assert_eq!(state.timestamp(), 100u64);
}

#[test]
fn test_combined_state_new_empty() {
    // Arrange
    let state: CombinedState<i32, u64> = CombinedState::new(vec![], 0);

    // Act & Assert
    assert!(state.is_empty());
    assert_eq!(state.len(), 0);
}

#[test]
fn test_combined_state_ord() {
    // Arrange
    let state1 = CombinedState::new(vec![(1, 10u64)], 10u64);
    let state2 = CombinedState::new(vec![(1, 20u64)], 20u64);

    // Act
    let state3 = CombinedState::new(vec![(2, 10u64)], 10u64);

    // Assert
    assert!(state1 < state2);
    assert!(state1 < state3);
}

#[test]
fn test_combined_state_pairs() {
    // Arrange
    let state = CombinedState::new(vec![(1, 10u64), (2, 20u64)], 20u64);

    // Act
    let pairs = state.pairs();

    // Assert
    assert_eq!(pairs, &[(1, 10u64), (2, 20u64)]);
}

#[test]
fn test_combined_state_partial_eq() {
    // Arrange
    let state1 = CombinedState::new(vec![(1, 10u64), (2, 10u64)], 10u64);
    let state2 = CombinedState::new(vec![(1, 10u64), (2, 10u64)], 10u64);

    // Act
    let state3 = CombinedState::new(vec![(1, 20u64), (2, 20u64)], 20u64);

    // Assert
    assert_eq!(state1, state2);
    assert_ne!(state1, state3);
}

#[test]
fn test_combined_state_single_element() {
    // Arrange
    let state = CombinedState::new(vec![(42, 1u64)], 1u64);

    // Act & Assert
    assert_eq!(state.len(), 1);
    assert!(!state.is_empty());
    assert_eq!(state.values()[0], 42);
}

#[test]
fn test_combined_state_timestamped_into_inner() {
    // Arrange
    let state = CombinedState::new(vec![(42, 555u64), (84, 555u64)], 555u64);
    let cloned = state.clone();

    // Act
    let inner = state.into_inner();

    // Assert
    assert_eq!(inner, cloned);
}

#[test]
fn test_combined_state_timestamped_timestamp() {
    // Arrange
    let state = CombinedState::new(vec![(10, 999u64), (20, 999u64), (30, 999u64)], 999u64);

    // Act & Assert
    assert_eq!(state.timestamp(), 999u64);
}

#[test]
fn test_combined_state_timestamped_with_timestamp() {
    // Arrange
    let original = CombinedState::new(vec![(1, 100u64), (2, 100u64), (3, 100u64)], 100u64);

    // Act
    let new_state = CombinedState::with_timestamp(original, 200u64);

    // Assert
    assert_eq!(new_state.values(), vec![1, 2, 3]);
    assert_eq!(new_state.timestamp(), 200u64);
}

#[test]
fn test_combined_state_values() {
    // Arrange
    let state = CombinedState::new(
        vec![
            ("a".to_string(), 42u64),
            ("b".to_string(), 42u64),
            ("c".to_string(), 42u64),
        ],
        42u64,
    );

    // Act & Assert
    assert_eq!(
        state.values(),
        vec!["a".to_string(), "b".to_string(), "c".to_string()]
    );
}

#[test]
fn test_combined_state_with_complex_types() {
    // Arrange
    #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
    struct Complex {
        id: u32,
        name: String,
    }

    let items = vec![
        Complex {
            id: 1,
            name: "first".to_string(),
        },
        Complex {
            id: 2,
            name: "second".to_string(),
        },
    ];

    let pairs: Vec<(Complex, u64)> = items.iter().map(|v| (v.clone(), 100u64)).collect();

    // Act
    let state = CombinedState::new(pairs, 100u64);

    // Assert
    assert_eq!(state.values(), items);
}

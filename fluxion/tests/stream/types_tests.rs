// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::timestamped::Timestamped;
use fluxion_rx::stream::types::{CombinedState, WithPrevious};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct TestItem<T> {
    value: T,
    timestamp: u64,
}

impl<T> TestItem<T> {
    fn new(value: T, timestamp: u64) -> Self {
        Self { value, timestamp }
    }
}

impl<T: Clone + Send + Sync + 'static> HasTimestamp for TestItem<T> {
    type Timestamp = u64;

    fn timestamp(&self) -> Self::Timestamp {
        self.timestamp
    }
}

impl<T: Clone + Send + Sync + 'static> Timestamped for TestItem<T> {
    type Inner = T;

    fn with_timestamp(value: Self::Inner, timestamp: Self::Timestamp) -> Self {
        Self { value, timestamp }
    }

    fn into_inner(self) -> Self::Inner {
        self.value
    }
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

#[test]
fn test_timestamped_trait_bounds_compile() {
    // Arrange
    fn requires_timestamped<T: Timestamped>(_value: T) {}
    let wp = WithPrevious::new(None, TestItem::new(42, 100u64));
    let state = CombinedState::new(vec![(1, 50u64), (2, 50u64), (3, 50u64)], 50u64);

    // Act & Assert
    requires_timestamped(wp);
    requires_timestamped(state);
}

#[test]
fn test_with_previous_as_pair_none() {
    // Arrange
    let wp: WithPrevious<i32> = WithPrevious::new(None, 42);

    // Act
    let pair = wp.as_pair();

    // Assert
    assert!(pair.is_none());
}

#[test]
fn test_with_previous_as_pair_some() {
    // Arrange
    let wp = WithPrevious::new(Some(100), 200);

    // Act
    let pair = wp.as_pair();

    // Assert
    assert!(pair.is_some());

    // Act
    let (prev, curr) = pair.unwrap();

    // Assert
    assert_eq!(*prev, 100);
    assert_eq!(*curr, 200);
}

#[test]
fn test_with_previous_clone() {
    // Arrange
    let wp = WithPrevious::new(Some(vec![1, 2]), vec![3, 4]);

    // Act
    let cloned = wp.clone();

    // Assert
    assert_eq!(wp, cloned);
}

#[test]
fn test_with_previous_combined_state_timestamp() {
    // Arrange
    let state = CombinedState::new(vec![(10, 333u64)], 333u64);

    // Act
    let wp = WithPrevious::new(None, state);

    // Assert
    assert_eq!(wp.timestamp(), 333u64);
}

#[test]
fn test_with_previous_containing_combined_state() {
    // Arrange
    let state1 = CombinedState::new(vec![(1, 100u64), (2, 100u64)], 100u64);
    let state2 = CombinedState::new(vec![(3, 200u64), (4, 200u64)], 200u64);

    // Act
    let wp = WithPrevious::new(Some(state1.clone()), state2.clone());

    // Assert
    assert!(wp.has_previous());

    // Act
    let (prev, curr) = wp.as_pair().unwrap();

    // Assert
    assert_eq!(prev.values(), vec![1, 2]);
    assert_eq!(curr.values(), vec![3, 4]);
}

#[test]
fn test_with_previous_debug() {
    // Arrange
    let wp = WithPrevious::new(Some(5), 10);

    // Act
    let debug_str = format!("{:?}", wp);

    // Assert
    assert!(debug_str.contains("previous"));
    assert!(debug_str.contains("current"));
}

#[test]
fn test_with_previous_has_previous_false() {
    // Arrange
    let wp: WithPrevious<String> = WithPrevious::new(None, "first".to_string());

    // Act & Assert
    assert!(!wp.has_previous());
}

#[test]
fn test_with_previous_has_previous_true() {
    // Arrange
    let wp = WithPrevious::new(Some("old"), "new");

    // Act & Assert
    assert!(wp.has_previous());
}

#[test]
fn test_with_previous_new() {
    // Arrange
    let wp = WithPrevious::new(Some(10), 20);

    // Act & Assert
    assert_eq!(wp.previous, Some(10));
    assert_eq!(wp.current, 20);
}

#[test]
fn test_with_previous_new_no_previous() {
    // Arrange
    let wp: WithPrevious<i32> = WithPrevious::new(None, 42);

    // Act & Assert
    assert_eq!(wp.previous, None);
    assert_eq!(wp.current, 42);
}

#[test]
fn test_with_previous_ord() {
    // Arrange
    let wp1 = WithPrevious::new(Some(1), 2);
    let wp2 = WithPrevious::new(Some(1), 3);

    // Act
    let wp3 = WithPrevious::new(Some(2), 1);

    // Assert
    assert!(wp1 < wp2);
    assert!(wp2 < wp3);
}

#[test]
fn test_with_previous_partial_eq() {
    // Arrange
    let wp1 = WithPrevious::new(Some(1), 2);
    let wp2 = WithPrevious::new(Some(1), 2);

    // Act
    let wp3 = WithPrevious::new(Some(1), 3);

    // Assert
    assert_eq!(wp1, wp2);
    assert_ne!(wp1, wp3);
}

#[test]
fn test_with_previous_same_values() {
    // Arrange
    let wp = WithPrevious::new(Some(5), 5);

    // Act & Assert
    assert!(wp.has_previous());

    // Act
    let (prev, curr) = wp.as_pair().unwrap();

    // Assert
    assert_eq!(prev, curr);
}

#[test]
fn test_with_previous_string_types() {
    // Arrange
    let wp = WithPrevious::new(Some("previous".to_string()), "current".to_string());

    // Act & Assert
    assert_eq!(wp.previous.as_ref().unwrap(), "previous");
    assert_eq!(&wp.current, "current");
}

#[test]
fn test_with_previous_timestamped_into_inner() {
    // Arrange
    let current = TestItem::new(42, 100u64);
    let previous = TestItem::new(10, 50u64);
    let wp = WithPrevious::new(Some(previous), current);

    // Act
    let inner = wp.into_inner();

    // Assert
    assert_eq!(inner, 42);
}

#[test]
fn test_with_previous_timestamped_timestamp() {
    // Arrange
    let current = TestItem::new(100, 42u64);

    // Act
    let wp = WithPrevious::new(None, current);

    // Assert
    assert_eq!(wp.timestamp(), 42u64);
}

#[test]
fn test_with_previous_timestamped_with_timestamp() {
    // Arrange
    let wp = WithPrevious::<TestItem<i32>>::with_timestamp(999, 123u64);

    // Act & Assert
    assert_eq!(wp.previous, None);
    assert_eq!(wp.current.timestamp(), 123u64);
    assert_eq!(wp.current.into_inner(), 999);
}

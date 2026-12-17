// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::timestamped::Timestamped;
use fluxion_rx::stream::combined_state::CombinedState;
use fluxion_rx::stream::with_previous::WithPrevious;
use fluxion_test_utils::sequenced::Sequenced;
use std::cmp::Ordering;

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
fn cmp_later_current_without_previous_orders_after() {
    // Arrange
    let without_previous = WithPrevious::new(None, Sequenced::with_timestamp(1, 10));

    // Act
    let with_previous = WithPrevious::new(
        Some(Sequenced::with_timestamp(1, 1)),
        Sequenced::with_timestamp(2, 2),
    );

    // Assert
    assert_eq!(without_previous.cmp(&with_previous), Ordering::Greater);
    assert_eq!(
        without_previous.partial_cmp(&with_previous),
        Some(Ordering::Greater)
    );
}

#[test]
fn cmp_same_current_orders_by_previous() {
    // Arrange
    let first = WithPrevious::new(None, Sequenced::with_timestamp(5, 5));

    // Act
    let later = WithPrevious::new(
        Some(Sequenced::with_timestamp(4, 4)),
        Sequenced::with_timestamp(5, 5),
    );

    // Assert
    assert_eq!(first.cmp(&later), Ordering::Less);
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
    let prev = wp.previous().unwrap();
    let curr = wp.current();

    // Assert
    assert_eq!(prev.values(), vec![1, 2]);
    assert_eq!(curr.values(), vec![3, 4]);
}

#[test]
fn test_with_previous_current() {
    // Arrange
    let wp = WithPrevious::new(Some(10), 20);

    // Act
    let current = wp.current();

    // Assert
    assert_eq!(*current, 20);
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
    assert_eq!(wp.previous(), Some(&10));
    assert_eq!(*wp.current(), 20);
}

#[test]
fn test_with_previous_new_no_previous() {
    // Arrange
    let wp: WithPrevious<i32> = WithPrevious::new(None, 42);

    // Act & Assert
    assert_eq!(wp.previous(), None);
    assert_eq!(*wp.current(), 42);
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
    assert!(wp3 < wp2);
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
fn test_with_previous_previous_none() {
    // Arrange
    let wp: WithPrevious<i32> = WithPrevious::new(None, 42);

    // Act
    let previous = wp.previous();

    // Assert
    assert_eq!(previous, None);
}

#[test]
fn test_with_previous_previous_some() {
    // Arrange
    let wp = WithPrevious::new(Some(10), 20);

    // Act
    let previous = wp.previous();

    // Assert
    assert_eq!(previous, Some(&10));
}

#[test]
fn test_with_previous_same_values() {
    // Arrange
    let wp = WithPrevious::new(Some(5), 5);

    // Act & Assert
    assert!(wp.has_previous());

    // Act
    let prev = wp.previous().unwrap();
    let curr = wp.current();

    // Assert
    assert_eq!(prev, curr);
}

#[test]
fn test_with_previous_string_types() {
    // Arrange
    let wp = WithPrevious::new(Some("previous".to_string()), "current".to_string());

    // Act & Assert
    assert_eq!(wp.previous().unwrap(), "previous");
    assert_eq!(wp.current(), "current");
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
    assert_eq!(wp.previous(), None);
    assert_eq!(wp.current().timestamp(), 123u64);
    assert_eq!(wp.current().clone().into_inner(), 999);
}

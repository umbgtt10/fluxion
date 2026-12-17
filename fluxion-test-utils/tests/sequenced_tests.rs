// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_test_utils::sequenced::Sequenced;
use std::cmp::Ordering;

#[test]
fn cmp_same_timestamp_orders_by_value() {
    // Arrange
    let smaller = Sequenced::with_timestamp(1, 7);

    // Act
    let larger = Sequenced::with_timestamp(2, 7);

    // Assert
    assert_ne!(smaller, larger);
    assert_eq!(smaller.cmp(&larger), Ordering::Less);
    assert_eq!(smaller.partial_cmp(&larger), Some(Ordering::Less));
}

#[test]
fn test_sequenced_clone_independence() {
    // Arrange
    let original = Sequenced::new(vec![1, 2, 3]);
    let cloned = original.clone();
    let cloned_timestamp = cloned.timestamp();

    // Act
    let mut cloned_values = cloned.into_inner();
    cloned_values.push(4);

    // Assert
    assert_eq!(*original.value(), vec![1, 2, 3]);
    assert_eq!(cloned_values, vec![1, 2, 3, 4]);
    assert_eq!(original.timestamp(), cloned_timestamp);
}

#[test]
fn test_sequenced_debug() {
    // Arrange
    let timestamped = Sequenced::new(42);

    // Act
    let debug_string = format!("{timestamped:?}");

    // Assert
    assert!(debug_string.contains("42"));
    assert!(debug_string.contains("value"));
    assert!(debug_string.contains("timestamp"));
}

#[test]
fn test_sequenced_display() {
    // Arrange
    let timestamped = Sequenced::new("hello world");

    // Act
    let displayed = timestamped.value().to_string();

    // Assert
    assert_eq!(displayed, "hello world");
}

#[test]
fn test_sequenced_display_with_number() {
    // Arrange
    let timestamped = Sequenced::new(12345);

    // Act
    let displayed = format!("{}", timestamped.value());

    // Assert
    assert_eq!(displayed, "12345");
}

#[test]
fn test_sequenced_equality_same_value_different_sequence() {
    // Arrange
    let item1 = Sequenced::new(42);

    // Act
    let item2 = Sequenced::new(42);

    // Assert
    assert_ne!(item1, item2);
}

#[test]
fn test_sequenced_equality_same_value_same_sequence() {
    // Arrange
    let item1 = Sequenced::new(42);

    // Act
    let item2 = item1.clone();

    // Assert
    assert_eq!(item1, item2);
}

#[test]
fn test_sequenced_inequality() {
    // Arrange
    let item1 = Sequenced::new(100);

    // Act
    let item2 = Sequenced::new(200);

    // Assert
    assert_ne!(item1, item2);
}

#[test]
fn test_sequenced_into_inner() {
    // Arrange
    let original_value = String::from("test value");
    let timestamped = Sequenced::new(original_value.clone());

    // Act
    let extracted = timestamped.into_inner();

    // Assert
    assert_eq!(extracted, original_value);
}

#[test]
fn test_sequenced_multiple_types() {
    // Arrange & Act
    let string_ts = Sequenced::new(String::from("text"));
    let int_ts = Sequenced::new(123);
    let vec_ts = Sequenced::new(vec![1, 2, 3]);
    let tuple_ts = Sequenced::new((1, "a"));

    // Assert
    assert!(string_ts.timestamp() < int_ts.timestamp());
    assert!(int_ts.timestamp() < vec_ts.timestamp());
    assert!(vec_ts.timestamp() < tuple_ts.timestamp());
}

#[test]
fn test_sequenced_new_assigns_sequence() {
    // Arrange & Act
    let item1 = Sequenced::new(42);
    let item2 = Sequenced::new(100);

    // Assert
    assert_ne!(item1.timestamp(), item2.timestamp());
    assert!(item1.timestamp() < item2.timestamp());
}

#[test]
fn test_sequenced_ord_consistent_with_timestamp() {
    // Arrange
    let early = Sequenced::new(999);

    // Act
    let late = Sequenced::new(1);

    // Assert
    assert!(early < late);
    assert_eq!(early.cmp(&late), Ordering::Less);
}

#[test]
fn test_sequenced_ordering() {
    // Arrange
    let first = Sequenced::new("first");
    let second = Sequenced::new("second");

    // Act
    let third = Sequenced::new("third");

    // Assert
    assert!(first < second);
    assert!(second < third);
    assert!(first < third);
}

#[test]
fn test_sequenced_partial_ord() {
    // Arrange
    let first = Sequenced::new("a");
    let second = Sequenced::new("z");

    // Act
    let comparison = first.partial_cmp(&second);

    // Assert
    assert_eq!(comparison, Some(Ordering::Less));
}

#[test]
fn test_sequenced_sequence_monotonic() {
    // Arrange & Act
    let items: Vec<Sequenced<i32>> = (0..10).map(Sequenced::new).collect();

    // Assert
    for i in 1..items.len() {
        assert!(items[i - 1].timestamp() <= items[i].timestamp());
    }
}

#[test]
fn test_sequenced_sorting_by_sequence() {
    // Arrange
    let item1 = Sequenced::new("third");
    let item2 = Sequenced::new("first");
    let item3 = Sequenced::new("second");

    let mut items = [item1.clone(), item2.clone(), item3.clone()];

    let original_order: Vec<_> = items.iter().map(|x| x.timestamp()).collect();

    // Act
    items.reverse();
    items.sort();

    // Assert
    let sorted_order: Vec<_> = items.iter().map(|x| x.timestamp()).collect();
    assert_eq!(sorted_order, original_order);
}

#[test]
fn test_sequenced_value() {
    // Arrange
    let seq = Sequenced::with_timestamp(String::from("hello"), 7);

    // Act
    let value = seq.value();

    // Assert
    assert_eq!(value, "hello");
}

#[test]
fn test_sequenced_value_field_public() {
    // Arrange
    let timestamped = Sequenced::new(String::from("public"));

    // Act & Assert
    assert_eq!(timestamped.value(), "public");
}

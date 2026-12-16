// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::timestamped::Timestamped;
use fluxion_rx::runtime::impls::tokio::tokio_runtime::TokioRuntime;
use fluxion_rx::runtime::impls::tokio::tokio_timer::TokioTimer;
use fluxion_rx::runtime::timer::Timer;
use fluxion_rx::time::instant_timestamped::InstantTimestamped;
use std::cmp::Ordering;
use std::f64::consts::PI;
use std::time::Duration;

#[test]
fn test_instant_timestamped_clone() {
    // Arrange
    let timer = TokioTimer;
    let instant = timer.now();
    let item: InstantTimestamped<i32, TokioRuntime> = InstantTimestamped::new(42, instant);

    // Act
    let cloned = item.clone();

    // Assert
    assert_eq!(cloned.value(), item.value());
    assert_eq!(cloned.timestamp(), item.timestamp());
}

#[test]
fn test_instant_timestamped_debug() {
    // Arrange
    let timer = TokioTimer;
    let instant = timer.now();
    let item: InstantTimestamped<i32, TokioRuntime> = InstantTimestamped::new(42, instant);

    // Act
    let debug_str = format!("{:?}", item);

    // Assert
    assert!(debug_str.contains("InstantTimestamped"));
    assert!(debug_str.contains("value"));
    assert!(debug_str.contains("42"));
}

#[test]
fn test_instant_timestamped_deref() {
    // Arrange
    let timer = TokioTimer;
    let instant = timer.now();

    // Act
    let item: InstantTimestamped<String, TokioRuntime> =
        InstantTimestamped::new("hello".to_string(), instant);

    // Assert
    // Test Deref - can call String methods directly
    assert_eq!(item.len(), 5);
    assert_eq!(item.as_str(), "hello");
    assert!(item.starts_with("hel"));
}

#[test]
fn test_instant_timestamped_deref_with_complex_type() {
    // Arrange
    #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
    struct Person {
        name: String,
        age: u32,
    }

    impl Person {
        fn is_adult(&self) -> bool {
            self.age >= 18
        }
    }

    let timer = TokioTimer;
    let instant = timer.now();
    let person = Person {
        name: "Alice".to_string(),
        age: 25,
    };

    // Act
    let item: InstantTimestamped<Person, TokioRuntime> = InstantTimestamped::new(person, instant);

    // Assert
    // Can call Person methods through Deref
    assert!(item.is_adult());
    assert_eq!(item.age, 25);
    assert_eq!(item.name, "Alice");
}

#[test]
fn test_instant_timestamped_equality() {
    // Arrange
    let timer = TokioTimer;
    let instant1 = timer.now();
    let instant2 = instant1 + Duration::from_millis(1);

    let item1: InstantTimestamped<i32, TokioRuntime> = InstantTimestamped::new(42, instant1);
    let item2: InstantTimestamped<i32, TokioRuntime> = InstantTimestamped::new(42, instant1);
    let item3: InstantTimestamped<i32, TokioRuntime> = InstantTimestamped::new(42, instant2);

    // Act
    let item4: InstantTimestamped<i32, TokioRuntime> = InstantTimestamped::new(100, instant1);

    // Assert
    // Same value and timestamp
    assert_eq!(item1, item2);

    // Different timestamp
    assert_ne!(item1, item3);

    // Different value
    assert_ne!(item1, item4);
}

#[test]
fn test_instant_timestamped_has_timestamp() {
    // Arrange
    let timer = TokioTimer;
    let instant = timer.now();

    // Act
    let item: InstantTimestamped<i32, TokioRuntime> = InstantTimestamped::new(42, instant);

    // Assert
    assert_eq!(item.timestamp(), instant);
}

#[test]
fn test_instant_timestamped_into_inner() {
    // Arrange
    let timer = TokioTimer;
    let instant = timer.now();
    let item: InstantTimestamped<String, TokioRuntime> =
        InstantTimestamped::new("test".to_string(), instant);

    // Act
    let inner = item.into_inner();

    // Assert
    assert_eq!(inner, "test");
}

#[test]
fn test_instant_timestamped_new() {
    // Arrange
    let timer = TokioTimer;
    let instant = timer.now();

    // Act
    let item: InstantTimestamped<i32, TokioRuntime> = InstantTimestamped::new(42, instant);

    // Assert
    assert_eq!(*item.value(), 42);
    assert_eq!(item.timestamp(), instant);
}

#[test]
fn test_instant_timestamped_ordering() {
    // Arrange
    let timer = TokioTimer;
    let instant1 = timer.now();
    let instant2 = instant1 + Duration::from_millis(1);

    let item1: InstantTimestamped<i32, TokioRuntime> = InstantTimestamped::new(100, instant1);

    // Act
    let item2: InstantTimestamped<i32, TokioRuntime> = InstantTimestamped::new(42, instant2);

    // Assert
    // Ordering based on timestamp, not value
    assert_eq!(item1.partial_cmp(&item2), Some(Ordering::Less));
    assert_eq!(item2.partial_cmp(&item1), Some(Ordering::Greater));
    assert_eq!(item1.cmp(&item2), Ordering::Less);
    assert_eq!(item2.cmp(&item1), Ordering::Greater);

    assert!(item1 < item2);
    assert!(item2 > item1);
}

#[test]
fn test_instant_timestamped_ordering_same_timestamp() {
    // Arrange
    let timer = TokioTimer;
    let instant = timer.now();

    let item1: InstantTimestamped<i32, TokioRuntime> = InstantTimestamped::new(42, instant);

    // Act
    let item2: InstantTimestamped<i32, TokioRuntime> = InstantTimestamped::new(100, instant);

    // Assert
    // Same timestamp = equal ordering
    assert_eq!(item1.partial_cmp(&item2), Some(Ordering::Equal));
    assert_eq!(item1.cmp(&item2), Ordering::Equal);
}

#[test]
fn test_instant_timestamped_trait_bounds() {
    // Test that InstantTimestamped works with types that have different trait bounds

    // Arrange
    // Type with all traits
    #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
    struct FullTraits(i32);

    let timer = TokioTimer;
    let instant = timer.now();

    // Act
    let item: InstantTimestamped<FullTraits, TokioRuntime> =
        InstantTimestamped::new(FullTraits(42), instant);

    // Assert
    assert_eq!(item.0, 42);

    // Act
    // Type without Ord (should still work for basic operations)
    #[derive(Debug, Clone, PartialEq)]
    struct PartialOnly(f64);

    let item2: InstantTimestamped<PartialOnly, TokioRuntime> =
        InstantTimestamped::new(PartialOnly(PI), instant);

    // Assert
    assert_eq!(item2.0, PI);
}

#[test]
fn test_instant_timestamped_value() {
    // Arrange
    let timer = TokioTimer;
    let item: InstantTimestamped<String, TokioRuntime> =
        InstantTimestamped::new(String::from("hello"), timer.now());

    // Act
    let value = item.value();

    // Assert
    assert_eq!(value, "hello");
}

#[test]
fn test_instant_timestamped_vector_sorting() {
    // Arrange
    let timer = TokioTimer;
    let instant1 = timer.now();
    let instant2 = instant1 + Duration::from_millis(1);
    let instant3 = instant2 + Duration::from_millis(1);

    let mut items = [
        InstantTimestamped::<i32, TokioRuntime>::new(3, instant3),
        InstantTimestamped::<i32, TokioRuntime>::new(1, instant1),
        InstantTimestamped::<i32, TokioRuntime>::new(2, instant2),
    ];

    // Act
    items.sort();

    // Assert
    assert_eq!(*items[0].value(), 1);
    assert_eq!(*items[1].value(), 2);
    assert_eq!(*items[2].value(), 3);
}

#[test]
fn test_instant_timestamped_with_option() {
    // Arrange
    let timer = TokioTimer;
    let instant = timer.now();

    let item1: InstantTimestamped<Option<i32>, TokioRuntime> =
        InstantTimestamped::new(Some(42), instant);

    // Act
    let item2: InstantTimestamped<Option<i32>, TokioRuntime> =
        InstantTimestamped::new(None, instant);

    // Assert
    assert_eq!(*item1, Some(42));
    assert_eq!(*item2, None);
}

#[test]
fn test_instant_timestamped_with_timestamp() {
    // Arrange
    let timer = TokioTimer;
    let instant1 = timer.now();
    let instant2 = timer.now();

    // Act
    let item: InstantTimestamped<i32, TokioRuntime> =
        InstantTimestamped::with_timestamp(42, instant1);

    // Assert
    assert_eq!(*item.value(), 42);
    assert_eq!(item.timestamp(), instant1);

    // Act
    // Test replacing timestamp
    let item2: InstantTimestamped<i32, TokioRuntime> =
        InstantTimestamped::with_timestamp(100, instant2);

    // Assert
    assert_eq!(*item2.value(), 100);
    assert_eq!(item2.timestamp(), instant2);
}

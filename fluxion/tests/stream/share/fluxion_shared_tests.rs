// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::stream_item::StreamItem;
use fluxion_core::subject_error::SubjectError;
use fluxion_core::timestamped::Timestamped;
use fluxion_rx::stream::combine_latest::combine_latest_ext::CombineLatestExt;
use fluxion_rx::stream::combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt;
use fluxion_rx::stream::distinct_until_changed::distinct_until_changed_ext::DistinctUntilChangedExt;
use fluxion_rx::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::stream::on_error::on_error_ext::OnErrorExt;
use fluxion_rx::stream::scan_ordered::scan_ordered_ext::ScanOrderedExt;
use fluxion_rx::stream::share::share_ext::ShareExt;
use fluxion_test_utils::helpers::{test_channel, test_channel_with_errors, unwrap_value};
use fluxion_test_utils::person::Person;
use fluxion_test_utils::sequenced::Sequenced;
use fluxion_test_utils::test_data::TestData;
use fluxion_test_utils::test_stream_ext::TestStreamExt;
use futures::StreamExt;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use tokio::task::yield_now;

#[tokio::test]
async fn drop_closes_subject_and_cancels_task() {
    // Arrange
    let (tx, rx) = test_channel::<Sequenced<TestData>>();
    let source = rx;

    let shared = source.share();
    let mut sub = shared.subscribe().unwrap();

    // Act
    // Drop the shared (should close subject)
    drop(shared);

    // Try to send - should work (sender not connected to shared)
    let _ = tx.unbounded_send(Sequenced::new(TestData::person_diane()));

    // Assert
    // Subscriber should complete (subject closed)
    sub.assert_ended(500).await;
}

#[tokio::test]
async fn each_subscriber_can_chain_independently() {
    // Arrange
    let (tx, rx) = test_channel::<Sequenced<TestData>>();
    let source = rx;

    let shared = source.share();

    // Each subscriber chains differently
    // Filter: only people older than 30
    let mut filtered = shared
        .subscribe()
        .unwrap()
        .filter_ordered(|data| matches!(data, TestData::Person(p) if p.age > 30));

    // Map: add 10 years to age
    let mut mapped = shared.subscribe().unwrap().map_ordered(|data| {
        let updated = match data.into_inner() {
            TestData::Person(p) => TestData::Person(Person {
                name: p.name,
                age: p.age + 10,
            }),
            other => other,
        };
        Sequenced::new(updated)
    });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))
        .unwrap(); // Alice(25): filtered out, mapped to 35
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))
        .unwrap(); // Charlie(35): passes filter, mapped to 45

    // Assert
    assert!(matches!(
        unwrap_value(Some(filtered.unwrap_next(500).await)).into_inner(),
        TestData::Person(ref p) if p.name == "Charlie" && p.age == 35
    ));

    assert!(matches!(
        unwrap_value(Some(mapped.unwrap_next(500).await)).into_inner(),
        TestData::Person(ref p) if p.name == "Alice" && p.age == 35
    ));
    assert!(matches!(
        unwrap_value(Some(mapped.unwrap_next(500).await)).into_inner(),
        TestData::Person(ref p) if p.name == "Charlie" && p.age == 45
    ));
}

#[tokio::test]
async fn empty_source_stream_completes_subscribers_immediately() {
    // Arrange
    let (tx, rx) = test_channel::<Sequenced<TestData>>();
    let source = rx;
    let shared = source.share();
    let mut sub = shared.subscribe().unwrap();

    // Act - the source completes with no items
    drop(tx);

    // Assert - subscriber completes without receiving any items
    sub.assert_ended(500).await;
}

#[tokio::test]
async fn high_subscriber_count_broadcasts_correctly() {
    // Arrange
    let (tx, rx) = test_channel::<Sequenced<TestData>>();
    let source = rx;

    let shared = source.share();

    // Create many subscribers
    const SUBSCRIBER_COUNT: usize = 50;
    let mut subscribers: Vec<_> = (0..SUBSCRIBER_COUNT)
        .map(|_| shared.subscribe().unwrap())
        .collect();

    // Act - send items
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))
        .unwrap();
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))
        .unwrap();

    // Assert - all subscribers receive both items
    for (i, sub) in subscribers.iter_mut().enumerate() {
        let first = unwrap_value(Some(sub.unwrap_next(500).await)).into_inner();
        assert_eq!(
            first,
            TestData::person_alice(),
            "Subscriber {i} did not receive Alice"
        );

        let second = unwrap_value(Some(sub.unwrap_next(500).await)).into_inner();
        assert_eq!(
            second,
            TestData::person_bob(),
            "Subscriber {i} did not receive Bob"
        );
    }

    // Verify subscriber count
    assert_eq!(shared.subscriber_count(), SUBSCRIBER_COUNT);
}

#[tokio::test]
async fn is_closed_reflects_state() {
    // Arrange
    let (tx, rx) = test_channel::<Sequenced<TestData>>();
    let source = rx;

    let shared = source.share();

    // Act
    let mut sub = shared.subscribe().unwrap();

    // Assert
    assert!(!shared.is_closed());

    // Act
    drop(tx);

    // Assert
    // Wait for stream to close by checking subscriber completes
    sub.assert_ended(500).await;

    assert!(shared.is_closed());
}

#[tokio::test]
async fn late_subscriber_does_not_receive_past_items() {
    // Arrange
    let (tx, rx) = test_channel::<Sequenced<TestData>>();
    let source = rx;

    let shared = source.share();

    // Need an initial subscriber to consume items, otherwise they're buffered
    let mut _consumer = shared.subscribe().unwrap();

    // Act
    // Send before late subscriber subscribes
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))
        .unwrap();
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))
        .unwrap();

    // Consume items to ensure they're processed
    let _ = _consumer.unwrap_next(500).await;
    let _ = _consumer.unwrap_next(500).await;

    // Late subscriber
    let mut late_sub = shared.subscribe().unwrap();

    // Send after subscribing
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))
        .unwrap();

    // Assert
    assert_eq!(
        unwrap_value(Some(late_sub.unwrap_next(500).await)).into_inner(),
        TestData::person_charlie()
    );
}

#[tokio::test]
async fn share_broadcasts_to_multiple_subscribers() {
    // Arrange
    let (tx, rx) = test_channel::<Sequenced<TestData>>();
    let source = rx;

    let shared = source.share();
    let mut sub1 = shared.subscribe().unwrap();
    let mut sub2 = shared.subscribe().unwrap();

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))
        .unwrap();

    // Assert - both subscribers receive the same value
    assert_eq!(
        unwrap_value(Some(sub1.unwrap_next(500).await)).into_inner(),
        TestData::person_alice()
    );
    assert_eq!(
        unwrap_value(Some(sub2.unwrap_next(500).await)).into_inner(),
        TestData::person_alice()
    );
}

#[tokio::test]
async fn share_completes_subscribers_when_source_completes() {
    // Arrange
    let (tx, rx) = test_channel::<Sequenced<TestData>>();
    let source = rx;

    let shared = source.share();
    let mut sub1 = shared.subscribe().unwrap();

    // Act - drop sender to complete source
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))
        .unwrap();
    drop(tx);

    // Assert - subscriber receives value then completes
    assert_eq!(
        unwrap_value(Some(sub1.unwrap_next(500).await)).into_inner(),
        TestData::person_bob()
    );
    sub1.assert_ended(500).await;
}

#[tokio::test]
async fn share_propagates_errors_to_all_subscribers() {
    // Arrange
    let (tx, rx) = test_channel_with_errors::<Sequenced<TestData>>();
    let source = rx;

    let shared = source.share();
    let mut sub1 = shared.subscribe().unwrap();
    let mut sub2 = shared.subscribe().unwrap();

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("test error")))
        .unwrap();

    // Assert
    assert!(matches!(sub1.unwrap_next(500).await, StreamItem::Error(_)));
    assert!(matches!(sub2.unwrap_next(500).await, StreamItem::Error(_)));

    sub1.assert_ended(500).await;
    sub2.assert_ended(500).await;
}

#[tokio::test]
async fn shared_error_from_source_operator_propagates_to_subscribers() -> Result<()> {
    // Arrange
    let (tx, rx) = test_channel_with_errors::<Sequenced<TestData>>();

    let source = rx.map_ordered(|item| {
        // This operator runs on the source stream before sharing
        Sequenced::new(item.into_inner())
    });

    let shared = source.share();
    let mut sub1 = shared.subscribe().unwrap();
    let mut sub2 = shared.subscribe().unwrap();

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "upstream error",
    )))?;

    // Assert
    assert!(matches!(sub1.unwrap_next(500).await, StreamItem::Error(_)));
    assert!(matches!(sub2.unwrap_next(500).await, StreamItem::Error(_)));

    sub1.assert_ended(500).await;
    sub2.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn shared_error_propagates_through_chained_operators() -> Result<()> {
    // Arrange
    let (tx, rx) = test_channel_with_errors::<Sequenced<TestData>>();

    let source = rx.map_ordered(|data| {
        let updated = match data.into_inner() {
            TestData::Person(p) => TestData::Person(Person {
                name: p.name,
                age: p.age + 1,
            }),
            other => other,
        };
        Sequenced::new(updated)
    });

    let shared = source.share();

    let mut sub1 = shared
        .subscribe()
        .unwrap()
        .filter_ordered(|data| matches!(data, TestData::Person(_)))
        .map_ordered(|data| {
            let age = match data.into_inner() {
                TestData::Person(p) => p.age,
                _ => 0,
            };
            Sequenced::new(age)
        });

    let mut sub2 = shared.subscribe().unwrap().combine_with_previous();

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(sub1.unwrap_next(500).await)).into_inner(),
        26
    );

    // Act
    let with_prev = unwrap_value(Some(sub2.unwrap_next(500).await));

    // Assert
    assert!(!with_prev.has_previous());

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "pipeline failure",
    )))?;

    // Assert
    assert!(matches!(
        sub1.unwrap_next(500).await,
        StreamItem::Error(FluxionError::StreamProcessingError { context }) if context == "pipeline failure"
    ));
    assert!(matches!(
        sub2.unwrap_next(500).await,
        StreamItem::Error(FluxionError::StreamProcessingError { context }) if context == "pipeline failure"
    ));

    sub1.assert_ended(500).await;
    sub2.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn shared_multiple_errors_propagate_in_order() -> Result<()> {
    // Arrange
    let (tx, rx) = test_channel_with_errors::<Sequenced<TestData>>();
    let source = rx;

    let shared = source.share();
    let mut sub = shared.subscribe().unwrap();

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("first error")))?;

    // Assert
    assert!(matches!(
        sub.unwrap_next(500).await,
        StreamItem::Value(ref v) if matches!(v.value(), TestData::Person(ref p) if p.name == "Alice")
    ));

    assert!(matches!(
        sub.unwrap_next(500).await,
        StreamItem::Error(FluxionError::StreamProcessingError { context }) if context == "first error"
    ));

    // Note: After error, subject closes, so stream ends
    sub.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn shared_propagates_error_and_closes_all_subscribers() -> Result<()> {
    // Arrange
    let (tx, rx) = test_channel_with_errors::<Sequenced<TestData>>();
    let source = rx;

    let shared = source.share();
    let mut sub1 = shared.subscribe().unwrap();
    let mut sub2 = shared.subscribe().unwrap();
    let mut sub3 = shared.subscribe().unwrap();

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "critical failure",
    )))?;

    // Assert
    assert!(matches!(
        sub1.unwrap_next(500).await,
        StreamItem::Value(ref v) if matches!(v.value(), TestData::Person(ref p) if p.name == "Alice")
    ));
    assert!(matches!(
        sub2.unwrap_next(500).await,
        StreamItem::Value(ref v) if matches!(v.value(), TestData::Person(ref p) if p.name == "Alice")
    ));
    assert!(matches!(
        sub3.unwrap_next(500).await,
        StreamItem::Value(ref v) if matches!(v.value(), TestData::Person(ref p) if p.name == "Alice")
    ));

    assert!(matches!(
        sub1.unwrap_next(500).await,
        StreamItem::Error(FluxionError::StreamProcessingError { context }) if context == "critical failure"
    ));
    assert!(matches!(
        sub2.unwrap_next(500).await,
        StreamItem::Error(FluxionError::StreamProcessingError { context }) if context == "critical failure"
    ));
    assert!(matches!(
        sub3.unwrap_next(500).await,
        StreamItem::Error(FluxionError::StreamProcessingError { context }) if context == "critical failure"
    ));

    sub1.assert_ended(500).await;
    sub2.assert_ended(500).await;
    sub3.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn shared_with_combine_with_previous_tracks_state_per_subscriber() -> Result<()> {
    // Arrange
    let (tx, rx) = test_channel::<Sequenced<TestData>>();
    let source = rx;

    let shared = source.share();

    // Two subscribers both using combine_with_previous
    let mut sub1 = shared.subscribe().unwrap().combine_with_previous();
    let mut sub2 = shared.subscribe().unwrap().combine_with_previous();

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    let first1 = unwrap_value(Some(sub1.unwrap_next(500).await));

    // Assert
    assert!(!first1.has_previous());
    assert!(matches!(
        *first1.current().value(),
        TestData::Person(ref p) if p.name == "Alice"
    ));

    // Act
    let second1 = unwrap_value(Some(sub1.unwrap_next(500).await));

    // Assert
    assert!(second1.has_previous());
    assert!(matches!(
        *second1.current().value(),
        TestData::Person(ref p) if p.name == "Bob"
    ));
    assert!(matches!(
        *second1.previous().unwrap().value(),
        TestData::Person(ref p) if p.name == "Alice"
    ));

    // Act
    let first2 = unwrap_value(Some(sub2.unwrap_next(500).await));

    // Assert
    assert!(!first2.has_previous());

    // Act
    let second2 = unwrap_value(Some(sub2.unwrap_next(500).await));

    // Assert
    assert!(second2.has_previous());

    Ok(())
}

#[tokio::test]
async fn shared_with_distinct_until_changed_tracks_state_per_subscriber() -> Result<()> {
    // Arrange
    let (tx, rx) = test_channel::<Sequenced<TestData>>();
    let source = rx;

    let shared = source.share();

    // Two subscribers both using distinct_until_changed - each tracks state independently
    let mut sub1 = shared.subscribe().unwrap().distinct_until_changed();
    let mut sub2 = shared.subscribe().unwrap().distinct_until_changed();

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?; // back to Alice - should emit

    // Assert
    assert!(matches!(
        unwrap_value(Some(sub1.unwrap_next(500).await)).into_inner(),
        TestData::Person(ref p) if p.name == "Alice"
    ));
    assert!(matches!(
        unwrap_value(Some(sub1.unwrap_next(500).await)).into_inner(),
        TestData::Person(ref p) if p.name == "Bob"
    ));
    assert!(matches!(
        unwrap_value(Some(sub1.unwrap_next(500).await)).into_inner(),
        TestData::Person(ref p) if p.name == "Alice"
    ));

    assert!(matches!(
        unwrap_value(Some(sub2.unwrap_next(500).await)).into_inner(),
        TestData::Person(ref p) if p.name == "Alice"
    ));
    assert!(matches!(
        unwrap_value(Some(sub2.unwrap_next(500).await)).into_inner(),
        TestData::Person(ref p) if p.name == "Bob"
    ));
    assert!(matches!(
        unwrap_value(Some(sub2.unwrap_next(500).await)).into_inner(),
        TestData::Person(ref p) if p.name == "Alice"
    ));

    Ok(())
}

#[tokio::test]
async fn shared_with_filter_ordered_each_subscriber_filters_independently() -> Result<()> {
    // Arrange
    let (tx, rx) = test_channel::<Sequenced<TestData>>();
    let source = rx;

    let shared = source.share();

    // Two subscribers with different filter predicates
    let mut adults_only = shared
        .subscribe()
        .unwrap()
        .filter_ordered(|data| matches!(data, TestData::Person(p) if p.age >= 30));

    let mut young_only = shared
        .subscribe()
        .unwrap()
        .filter_ordered(|data| matches!(data, TestData::Person(p) if p.age < 30));

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?; // 25 - young
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?; // 30 - adult
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?; // 35 - adult

    // Assert
    assert!(matches!(
        unwrap_value(Some(adults_only.unwrap_next(500).await)).into_inner(),
        TestData::Person(ref p) if p.name == "Bob"
    ));
    assert!(matches!(
        unwrap_value(Some(adults_only.unwrap_next(500).await)).into_inner(),
        TestData::Person(ref p) if p.name == "Charlie"
    ));

    assert!(matches!(
        unwrap_value(Some(young_only.unwrap_next(500).await)).into_inner(),
        TestData::Person(ref p) if p.name == "Alice"
    ));

    Ok(())
}

#[tokio::test]
async fn shared_with_map_ordered_transforms_per_subscriber() -> Result<()> {
    // Arrange
    let (tx, rx) = test_channel::<Sequenced<TestData>>();
    let source = rx;

    let shared = source.share();

    // Two subscribers with different map transformations
    let mut add_10_years = shared.subscribe().unwrap().map_ordered(|data| {
        let updated = match data.into_inner() {
            TestData::Person(p) => TestData::Person(Person {
                name: p.name,
                age: p.age + 10,
            }),
            other => other,
        };
        Sequenced::new(updated)
    });

    let mut double_age = shared.subscribe().unwrap().map_ordered(|data| {
        let updated = match data.into_inner() {
            TestData::Person(p) => TestData::Person(Person {
                name: p.name,
                age: p.age * 2,
            }),
            other => other,
        };
        Sequenced::new(updated)
    });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?; // Alice, 25

    // Assert
    assert!(matches!(
        unwrap_value(Some(add_10_years.unwrap_next(500).await)).into_inner(),
        TestData::Person(ref p) if p.name == "Alice" && p.age == 35
    ));

    assert!(matches!(
        unwrap_value(Some(double_age.unwrap_next(500).await)).into_inner(),
        TestData::Person(ref p) if p.name == "Alice" && p.age == 50
    ));

    Ok(())
}

#[tokio::test]
async fn shared_with_mixed_combine_latest_combines_subscribers() -> Result<()> {
    // Arrange
    let (tx1, rx1) = test_channel::<Sequenced<TestData>>();
    let (tx2, rx2) = test_channel::<Sequenced<TestData>>();
    let source = rx1;
    let stream = rx2;

    let shared = source.share();

    // Two subscribers from the same shared source, combined with combine_latest
    let mut combined = shared
        .subscribe()
        .unwrap()
        .combine_latest(vec![stream], |_| true);

    // Act - send items
    tx1.unbounded_send(Sequenced::new(TestData::person_charlie()))?;
    tx2.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert - combine_latest emits when both have values
    // After Alice is sent, both subscribers receive it, so we get (Alice, Alice)
    assert_eq!(
        combined
            .unwrap_next(500)
            .await
            .unwrap()
            .clone()
            .into_inner()
            .values()
            .clone(),
        vec![TestData::person_charlie(), TestData::person_alice()]
    );

    tx2.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // After Bob is sent, we get a combination with Bob on one side
    assert_eq!(
        combined
            .unwrap_next(500)
            .await
            .unwrap()
            .clone()
            .into_inner()
            .values()
            .clone(),
        vec![TestData::person_charlie(), TestData::person_bob()]
    );

    tx1.unbounded_send(Sequenced::new(TestData::person_diane()))?;

    // After Bob is sent, we get a combination with Bob on one side
    assert_eq!(
        combined
            .unwrap_next(500)
            .await
            .unwrap()
            .clone()
            .into_inner()
            .values()
            .clone(),
        vec![TestData::person_diane(), TestData::person_bob()]
    );

    Ok(())
}

#[tokio::test]
async fn shared_with_on_error_allows_selective_handling() -> Result<()> {
    // Arrange
    let (tx, rx) = test_channel_with_errors::<Sequenced<TestData>>();
    let source = rx;

    let shared = source.share();

    let mut tolerant = shared
        .subscribe()
        .unwrap()
        .on_error(|err| err.to_string().contains("transient"));

    let mut strict = shared.subscribe().unwrap();

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "transient network issue",
    )))?;

    // Assert
    assert!(matches!(
        tolerant.unwrap_next(500).await,
        StreamItem::Value(ref v) if matches!(v.value(), TestData::Person(ref p) if p.name == "Alice")
    ));
    assert!(matches!(
        strict.unwrap_next(500).await,
        StreamItem::Value(ref v) if matches!(v.value(), TestData::Person(ref p) if p.name == "Alice")
    ));

    // Note: After error, the shared stream closes, so we check strict first
    assert!(matches!(
        strict.unwrap_next(500).await,
        StreamItem::Error(_)
    ));

    // Both streams end after the error (shared closes on error)
    tolerant.assert_ended(500).await;
    strict.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn shared_with_scan_ordered_accumulates_per_subscriber() -> Result<()> {
    // Arrange
    let (tx, rx) = test_channel::<Sequenced<TestData>>();
    let source = rx;

    let shared = source.share();

    // Two subscribers with different scan accumulators
    let mut sum_ages = shared
        .subscribe()
        .unwrap()
        .scan_ordered::<Sequenced<u32>, _, _>(0u32, |acc, data: &TestData| {
            if let TestData::Person(p) = data {
                *acc += p.age;
            }
            *acc
        });

    let mut count_people = shared
        .subscribe()
        .unwrap()
        .scan_ordered::<Sequenced<u32>, _, _>(0u32, |acc, data: &TestData| {
            if matches!(data, TestData::Person(_)) {
                *acc += 1;
            }
            *acc
        });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?; // age 25
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?; // age 30
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?; // age 35

    let result = sum_ages.unwrap_next(500).await.unwrap();

    // Assert
    assert_eq!(result.into_inner(), 25);

    // Act
    let result = sum_ages.unwrap_next(500).await.unwrap();

    // Assert
    assert_eq!(result.into_inner(), 55);

    // Act
    let result = sum_ages.unwrap_next(500).await.unwrap();

    // Assert
    assert_eq!(result.into_inner(), 90);

    // Act
    let result = count_people.unwrap_next(500).await.unwrap();

    // Assert
    assert_eq!(result.into_inner(), 1);

    // Act
    let result = count_people.unwrap_next(500).await.unwrap();

    // Assert
    assert_eq!(result.into_inner(), 2);

    // Act
    let result = count_people.unwrap_next(500).await.unwrap();

    // Assert
    assert_eq!(result.into_inner(), 3);

    Ok(())
}

#[tokio::test]
async fn shared_with_transient_combine_latest_combines_subscribers() -> Result<()> {
    // Arrange
    let (tx, rx) = test_channel::<Sequenced<TestData>>();
    let source = rx;

    let shared = source.share();

    // Two subscribers from the same shared source, combined with combine_latest
    let mut combined = shared
        .subscribe()
        .unwrap()
        .combine_latest(vec![shared.subscribe().unwrap()], |_| true);
    // Subscribed last, so served last: once it holds an item, both above do
    let mut delivered = shared.subscribe().unwrap();

    // Act - send items
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    let _ = delivered.unwrap_next(500).await;

    // Assert - combine_latest emits when both have values
    // After Alice is sent, both subscribers receive it, so we get (Alice, Alice)
    assert_eq!(
        combined
            .unwrap_next(500)
            .await
            .unwrap()
            .clone()
            .into_inner()
            .values()
            .clone(),
        vec![TestData::person_alice(), TestData::person_alice()]
    );

    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    let _ = delivered.unwrap_next(500).await;

    // After Bob is sent, we get a combination with Bob on one side
    assert_eq!(
        combined
            .unwrap_next(500)
            .await
            .unwrap()
            .clone()
            .into_inner()
            .values()
            .clone(),
        vec![TestData::person_bob(), TestData::person_alice()]
    );

    assert_eq!(
        combined
            .unwrap_next(500)
            .await
            .unwrap()
            .clone()
            .into_inner()
            .values()
            .clone(),
        vec![TestData::person_bob(), TestData::person_bob()]
    );

    Ok(())
}

#[tokio::test]
async fn shared_with_transient_filtered_combine_latest_combines_subscribers() -> Result<()> {
    // Arrange
    let (tx, rx) = test_channel::<Sequenced<TestData>>();
    let source = rx;

    let shared = source.share();

    // Two subscribers from the same shared source, combined with combine_latest
    // Filter predicate checks that all values have the same timestamp (filters transients)
    let mut combined =
        shared
            .subscribe()
            .unwrap()
            .combine_latest(vec![shared.subscribe().unwrap()], |state| {
                // Only emit when all values have the same timestamp (stable state)
                state.timestamps().windows(2).all(|w| w[0] == w[1])
            });

    // Act - send items
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert - combine_latest emits when both have values with matching timestamps
    assert_eq!(
        combined
            .unwrap_next(500)
            .await
            .unwrap()
            .clone()
            .into_inner()
            .values()
            .clone(),
        vec![TestData::person_alice(), TestData::person_alice()]
    );

    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // After Bob is sent, both subscribers receive it with the same timestamp, so we get (Bob, Bob)
    assert_eq!(
        combined
            .unwrap_next(500)
            .await
            .unwrap()
            .clone()
            .into_inner()
            .values()
            .clone(),
        vec![TestData::person_bob(), TestData::person_bob()]
    );

    Ok(())
}

#[tokio::test]
async fn source_operators_run_once_per_emission() {
    // Arrange
    let call_count = Arc::new(AtomicUsize::new(0));
    let call_count_clone = call_count.clone();

    let (tx, rx) = test_channel::<Sequenced<TestData>>();

    // Source with tracked transformation (runs ONCE per item)
    let source = rx.map_ordered(move |data| {
        call_count_clone.fetch_add(1, Ordering::SeqCst);
        // Add 100 years to age
        let updated = match data.into_inner() {
            TestData::Person(p) => TestData::Person(Person {
                name: p.name,
                age: p.age + 100,
            }),
            other => other,
        };
        Sequenced::new(updated)
    });

    let shared = source.share();

    let mut sub1 = shared.subscribe().unwrap();
    let mut sub2 = shared.subscribe().unwrap();
    let mut sub3 = shared.subscribe().unwrap();

    // Act - send one item
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))
        .unwrap();

    // Consume from all subscribers
    let _ = sub1.next().await;
    let _ = sub2.next().await;
    let _ = sub3.next().await;

    // Assert - map_ordered ran exactly ONCE (not 3 times)
    assert_eq!(call_count.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn subscribe_after_close_returns_error() {
    // Arrange
    let (tx, rx) = test_channel::<Sequenced<TestData>>();
    let source = rx;

    let shared = source.share();
    let mut sub = shared.subscribe().unwrap();

    // Close by dropping sender and wait for it to propagate
    drop(tx);
    sub.assert_ended(500).await;

    // Act
    let result = shared.subscribe();

    // Assert
    assert!(matches!(result, Err(SubjectError::Closed)));
}

#[tokio::test]
async fn subscribe_first_subscriber_receives_items_sent_before_it() -> Result<()> {
    // Arrange
    let (tx, source) = test_channel::<Sequenced<i32>>();
    tx.unbounded_send(Sequenced::with_timestamp(1, 1))?;
    tx.unbounded_send(Sequenced::with_timestamp(2, 2))?;
    let shared = source.share();
    yield_now().await;

    // Act
    let mut subscriber = shared.subscribe()?;

    // Assert
    assert_eq!(
        subscriber.unwrap_next(500).await,
        StreamItem::Value(Sequenced::with_timestamp(1, 1))
    );
    assert_eq!(
        subscriber.unwrap_next(500).await,
        StreamItem::Value(Sequenced::with_timestamp(2, 2))
    );

    Ok(())
}

#[tokio::test]
async fn subscriber_count_tracks_active_subscribers() {
    // Arrange
    let (tx, rx) = test_channel::<Sequenced<TestData>>();
    let source = rx;

    // Act
    let shared = source.share();

    // Assert
    assert_eq!(shared.subscriber_count(), 0);

    // Act
    // Add subscribers
    let mut sub1 = shared.subscribe().unwrap();

    // Assert
    assert_eq!(shared.subscriber_count(), 1);

    // Act
    let sub2 = shared.subscribe().unwrap();

    // Assert
    assert_eq!(shared.subscriber_count(), 2);

    // Act
    // Drop one subscriber and send to trigger cleanup
    drop(sub2);
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))
        .unwrap();

    // Consume to trigger cleanup
    let _ = sub1.unwrap_next(500).await;

    // Assert
    // Count decreases after cleanup
    assert_eq!(shared.subscriber_count(), 1);
}

#[tokio::test]
async fn subscriber_dropped_mid_stream_does_not_affect_others() {
    // Arrange
    let (tx, rx) = test_channel::<Sequenced<TestData>>();
    let source = rx;

    let shared = source.share();
    let mut sub1 = shared.subscribe().unwrap();
    let mut sub2 = shared.subscribe().unwrap();
    let sub3 = shared.subscribe().unwrap(); // Will be dropped

    // Act - send first item
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))
        .unwrap();

    // Consume from all three
    let _ = sub1.unwrap_next(500).await;
    let _ = sub2.unwrap_next(500).await;

    // Drop sub3 mid-stream (simulating subscriber being dropped)
    drop(sub3);

    // Send more items - remaining subscribers should still receive them
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))
        .unwrap();
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))
        .unwrap();

    // Assert - sub1 and sub2 still receive items
    assert_eq!(
        unwrap_value(Some(sub1.unwrap_next(500).await)).into_inner(),
        TestData::person_bob()
    );
    assert_eq!(
        unwrap_value(Some(sub2.unwrap_next(500).await)).into_inner(),
        TestData::person_bob()
    );
    assert_eq!(
        unwrap_value(Some(sub1.unwrap_next(500).await)).into_inner(),
        TestData::person_charlie()
    );
    assert_eq!(
        unwrap_value(Some(sub2.unwrap_next(500).await)).into_inner(),
        TestData::person_charlie()
    );
}

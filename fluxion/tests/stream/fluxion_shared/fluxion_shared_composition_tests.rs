// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

//! Composition tests for `FluxionShared` with other operators.

use anyhow::Result;
use fluxion_core::timestamped::Timestamped;
use fluxion_rx::stream::combine_latest::combine_latest_ext::CombineLatestExt;
use fluxion_rx::stream::combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt;
use fluxion_rx::stream::distinct_until_changed::distinct_until_changed_ext::DistinctUntilChangedExt;
use fluxion_rx::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::stream::scan_ordered::scan_ordered_ext::ScanOrderedExt;
use fluxion_rx::stream::share::share_ext::ShareExt;
use fluxion_test_utils::person::Person;
use fluxion_test_utils::test_data::{
    person_alice, person_bob, person_charlie, person_diane, TestData,
};
use fluxion_test_utils::{
    helpers::{test_channel, unwrap_stream, unwrap_value},
    sequenced::Sequenced,
};

#[tokio::test]
async fn shared_with_combine_with_previous_tracks_state_per_subscriber() -> Result<()> {
    // Arrange
    let (tx, rx) = test_channel::<Sequenced<TestData>>();
    let source = rx;

    let shared = source.share();

    // Two subscribers both using combine_with_previous
    let mut sub1 = shared.subscribe().unwrap().combine_with_previous();
    let mut sub2 = shared.subscribe().unwrap().combine_with_previous();

    // Act - send two items
    tx.unbounded_send(Sequenced::new(person_alice()))?;
    tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert sub1 - first item has no previous
    let first1 = unwrap_value(Some(unwrap_stream(&mut sub1, 500).await));
    assert!(!first1.has_previous());
    assert!(matches!(
        first1.current.into_inner(),
        TestData::Person(ref p) if p.name == "Alice"
    ));

    // Assert sub1 - second item has Alice as previous
    let second1 = unwrap_value(Some(unwrap_stream(&mut sub1, 500).await));
    assert!(second1.has_previous());
    assert!(matches!(
        second1.current.into_inner(),
        TestData::Person(ref p) if p.name == "Bob"
    ));
    assert!(matches!(
        second1.previous.unwrap().into_inner(),
        TestData::Person(ref p) if p.name == "Alice"
    ));

    // Assert sub2 sees the same pattern independently
    let first2 = unwrap_value(Some(unwrap_stream(&mut sub2, 500).await));
    assert!(!first2.has_previous());

    let second2 = unwrap_value(Some(unwrap_stream(&mut sub2, 500).await));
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

    // Act - send sequence with duplicates: Alice, Alice, Bob, Bob, Alice
    tx.unbounded_send(Sequenced::new(person_alice()))?;
    tx.unbounded_send(Sequenced::new(person_alice()))?;
    tx.unbounded_send(Sequenced::new(person_bob()))?;
    tx.unbounded_send(Sequenced::new(person_bob()))?;
    tx.unbounded_send(Sequenced::new(person_alice()))?; // back to Alice - should emit

    // Assert sub1 - receives Alice, Bob, Alice (duplicates filtered)
    assert!(matches!(
        unwrap_value(Some(unwrap_stream(&mut sub1, 500).await)).into_inner(),
        TestData::Person(ref p) if p.name == "Alice"
    ));
    assert!(matches!(
        unwrap_value(Some(unwrap_stream(&mut sub1, 500).await)).into_inner(),
        TestData::Person(ref p) if p.name == "Bob"
    ));
    assert!(matches!(
        unwrap_value(Some(unwrap_stream(&mut sub1, 500).await)).into_inner(),
        TestData::Person(ref p) if p.name == "Alice"
    ));

    // Assert sub2 - receives the same pattern independently
    assert!(matches!(
        unwrap_value(Some(unwrap_stream(&mut sub2, 500).await)).into_inner(),
        TestData::Person(ref p) if p.name == "Alice"
    ));
    assert!(matches!(
        unwrap_value(Some(unwrap_stream(&mut sub2, 500).await)).into_inner(),
        TestData::Person(ref p) if p.name == "Bob"
    ));
    assert!(matches!(
        unwrap_value(Some(unwrap_stream(&mut sub2, 500).await)).into_inner(),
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

    // Act - send people of various ages
    tx.unbounded_send(Sequenced::new(person_alice()))?; // 25 - young
    tx.unbounded_send(Sequenced::new(person_bob()))?; // 30 - adult
    tx.unbounded_send(Sequenced::new(person_charlie()))?; // 35 - adult

    // Assert - adults_only sees Bob and Charlie
    assert!(matches!(
        unwrap_value(Some(unwrap_stream(&mut adults_only, 500).await)).into_inner(),
        TestData::Person(ref p) if p.name == "Bob"
    ));
    assert!(matches!(
        unwrap_value(Some(unwrap_stream(&mut adults_only, 500).await)).into_inner(),
        TestData::Person(ref p) if p.name == "Charlie"
    ));

    // Assert - young_only sees Alice
    assert!(matches!(
        unwrap_value(Some(unwrap_stream(&mut young_only, 500).await)).into_inner(),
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
            TestData::Person(p) => TestData::Person(Person::new(p.name, p.age + 10)),
            other => other,
        };
        Sequenced::new(updated)
    });

    let mut double_age = shared.subscribe().unwrap().map_ordered(|data| {
        let updated = match data.into_inner() {
            TestData::Person(p) => TestData::Person(Person::new(p.name, p.age * 2)),
            other => other,
        };
        Sequenced::new(updated)
    });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?; // Alice, 25

    // Assert - add_10_years sees Alice at 35
    assert!(matches!(
        unwrap_value(Some(unwrap_stream(&mut add_10_years, 500).await)).into_inner(),
        TestData::Person(ref p) if p.name == "Alice" && p.age == 35
    ));

    // Assert - double_age sees Alice at 50
    assert!(matches!(
        unwrap_value(Some(unwrap_stream(&mut double_age, 500).await)).into_inner(),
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
    tx1.unbounded_send(Sequenced::new(person_charlie()))?;
    tx2.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert - combine_latest emits when both have values
    // After Alice is sent, both subscribers receive it, so we get (Alice, Alice)
    assert_eq!(
        unwrap_stream(&mut combined, 500)
            .await
            .unwrap()
            .clone()
            .into_inner()
            .values()
            .clone(),
        vec![person_charlie(), person_alice()]
    );

    tx2.unbounded_send(Sequenced::new(person_bob()))?;

    // After Bob is sent, we get a combination with Bob on one side
    assert_eq!(
        unwrap_stream(&mut combined, 500)
            .await
            .unwrap()
            .clone()
            .into_inner()
            .values()
            .clone(),
        vec![person_charlie(), person_bob()]
    );

    tx1.unbounded_send(Sequenced::new(person_diane()))?;

    // After Bob is sent, we get a combination with Bob on one side
    assert_eq!(
        unwrap_stream(&mut combined, 500)
            .await
            .unwrap()
            .clone()
            .into_inner()
            .values()
            .clone(),
        vec![person_diane(), person_bob()]
    );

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
        .scan_ordered(0u32, |acc, data: &TestData| {
            if let TestData::Person(p) = data {
                *acc += p.age;
            }
            *acc
        });

    let mut count_people =
        shared
            .subscribe()
            .unwrap()
            .scan_ordered(0u32, |acc, data: &TestData| {
                if matches!(data, TestData::Person(_)) {
                    *acc += 1;
                }
                *acc
            });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?; // age 25
    tx.unbounded_send(Sequenced::new(person_bob()))?; // age 30
    tx.unbounded_send(Sequenced::new(person_charlie()))?; // age 35

    // Assert sum_ages: 25, 55, 90
    let result = unwrap_stream::<Sequenced<u32>, _>(&mut sum_ages, 500)
        .await
        .unwrap();
    assert_eq!(result.into_inner(), 25);
    let result = unwrap_stream::<Sequenced<u32>, _>(&mut sum_ages, 500)
        .await
        .unwrap();
    assert_eq!(result.into_inner(), 55);
    let result = unwrap_stream::<Sequenced<u32>, _>(&mut sum_ages, 500)
        .await
        .unwrap();
    assert_eq!(result.into_inner(), 90);

    // Assert count_people: 1, 2, 3
    let result = unwrap_stream::<Sequenced<u32>, _>(&mut count_people, 500)
        .await
        .unwrap();
    assert_eq!(result.into_inner(), 1);
    let result = unwrap_stream::<Sequenced<u32>, _>(&mut count_people, 500)
        .await
        .unwrap();
    assert_eq!(result.into_inner(), 2);
    let result = unwrap_stream::<Sequenced<u32>, _>(&mut count_people, 500)
        .await
        .unwrap();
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
    tx.unbounded_send(Sequenced::new(person_alice()))?;
    let _ = unwrap_stream(&mut delivered, 500).await;

    // Assert - combine_latest emits when both have values
    // After Alice is sent, both subscribers receive it, so we get (Alice, Alice)
    assert_eq!(
        unwrap_stream(&mut combined, 500)
            .await
            .unwrap()
            .clone()
            .into_inner()
            .values()
            .clone(),
        vec![person_alice(), person_alice()]
    );

    tx.unbounded_send(Sequenced::new(person_bob()))?;
    let _ = unwrap_stream(&mut delivered, 500).await;

    // After Bob is sent, we get a combination with Bob on one side
    assert_eq!(
        unwrap_stream(&mut combined, 500)
            .await
            .unwrap()
            .clone()
            .into_inner()
            .values()
            .clone(),
        vec![person_bob(), person_alice()]
    );

    assert_eq!(
        unwrap_stream(&mut combined, 500)
            .await
            .unwrap()
            .clone()
            .into_inner()
            .values()
            .clone(),
        vec![person_bob(), person_bob()]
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
    tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert - combine_latest emits when both have values with matching timestamps
    assert_eq!(
        unwrap_stream(&mut combined, 500)
            .await
            .unwrap()
            .clone()
            .into_inner()
            .values()
            .clone(),
        vec![person_alice(), person_alice()]
    );

    tx.unbounded_send(Sequenced::new(person_bob()))?;

    // After Bob is sent, both subscribers receive it with the same timestamp, so we get (Bob, Bob)
    assert_eq!(
        unwrap_stream(&mut combined, 500)
            .await
            .unwrap()
            .clone()
            .into_inner()
            .values()
            .clone(),
        vec![person_bob(), person_bob()]
    );

    Ok(())
}

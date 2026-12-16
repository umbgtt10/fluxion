// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_core::into_stream::IntoStream;
use fluxion_core::stream_item::StreamItem;
use fluxion_core::timestamped::Timestamped;
use fluxion_rx::stream::combine_latest::combine_latest_ext::CombineLatestExt;
use fluxion_rx::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt;
use fluxion_rx::stream::merge_with::merged_stream::MergedStream;
use fluxion_rx::stream::ordered_merge::ordered_stream_ext::OrderedStreamExt;
use fluxion_rx::stream::scan_ordered::scan_ordered_ext::ScanOrderedExt;
use fluxion_test_utils::{
    helpers::{assert_no_element_emitted, test_channel, unwrap_stream},
    sequenced::Sequenced,
    test_data::{
        animal_dog, person_alice, person_bob, person_charlie, person_dave, person_diane,
        plant_rose, TestData,
    },
};

#[tokio::test]
async fn test_combine_latest_filter_ordered() -> Result<()> {
    // Arrange
    let (p_tx, p_rx) = test_channel::<Sequenced<TestData>>();
    let (a_tx, a_rx) = test_channel::<Sequenced<TestData>>();

    let mut stream = p_rx
        .combine_latest(vec![a_rx], |_| true)
        .filter_ordered(|wrapper| {
            let state = &wrapper.clone().into_inner();
            match &state.values()[0] {
                TestData::Person(p) => p.age > 30,
                _ => false,
            }
        });

    // Act
    p_tx.unbounded_send(Sequenced::new(person_alice()))?;
    a_tx.unbounded_send(Sequenced::new(animal_dog()))?;
    p_tx.unbounded_send(Sequenced::new(person_charlie()))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut stream, 500).await,
        StreamItem::Value(val) if {
            let state = val.values();
            state[0] == person_charlie() && state[1] == animal_dog()
        }
    ));

    // Act
    p_tx.unbounded_send(Sequenced::new(person_diane()))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut stream, 500).await,
        StreamItem::Value(val) if {
            let state = val.values();
            state[0] == person_diane()
        }
    ));

    Ok(())
}

#[tokio::test]
async fn test_merge_with_chaining_filter_ordered() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();

    let mut result = MergedStream::seed::<Sequenced<usize>>(0)
        .merge_with(stream, |_item: TestData, state| {
            *state += 1;
            *state
        })
        .into_stream()
        .filter_ordered(|&value| value > 2);

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    assert_no_element_emitted(&mut result, 500).await;

    // Act
    tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    assert_no_element_emitted(&mut result, 500).await;

    // Act
    tx.unbounded_send(Sequenced::new(person_charlie()))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 500).await,
        StreamItem::Value(val) if val.value == 3
    ));

    // Act
    tx.unbounded_send(Sequenced::new(person_dave()))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 500).await,
        StreamItem::Value(val) if val.value == 4
    ));

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_filter_ordered() -> Result<()> {
    // Arrange
    let (s1_tx, s1_rx) = test_channel::<Sequenced<TestData>>();
    let (s2_tx, s2_rx) = test_channel::<Sequenced<TestData>>();

    let mut stream = s1_rx
        .ordered_merge(vec![s2_rx])
        .filter_ordered(|test_data| !matches!(test_data, TestData::Animal(_)));

    // Act
    s1_tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut stream, 500).await,
        StreamItem::Value(val) if val.value == person_alice()
    ));

    // Act
    s2_tx.unbounded_send(Sequenced::new(animal_dog()))?;
    s1_tx.unbounded_send(Sequenced::new(plant_rose()))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut stream, 500).await,
        StreamItem::Value(val) if val.value == plant_rose()
    ));

    // Act
    s2_tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut stream, 500).await,
        StreamItem::Value(val) if val.value == person_bob()
    ));

    Ok(())
}

#[tokio::test]
async fn test_scan_ordered_composed_with_filter() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();

    let accumulator = |count: &mut i32, _: &TestData| {
        *count += 1;
        *count
    };

    let mut result = stream
        .scan_ordered(0, accumulator)
        .filter_ordered(|count| count % 2 == 0);

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    assert_no_element_emitted(&mut result, 500).await;

    // Act
    tx.unbounded_send(Sequenced::new(person_bob()))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<i32>, _>(&mut result, 500).await,
        StreamItem::Value(val) if val.value == 2
    ));

    // Act
    tx.unbounded_send(Sequenced::new(person_charlie()))?;

    // Assert
    assert_no_element_emitted(&mut result, 500).await;

    // Act
    tx.unbounded_send(Sequenced::new(person_dave()))?;

    // Assert
    assert!(matches!(
        unwrap_stream::<Sequenced<i32>, _>(&mut result, 500).await,
        StreamItem::Value(val) if val.value == 4
    ));

    Ok(())
}

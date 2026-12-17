// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::ordered_merge::permutations::{
    Channels, Merged, assert_every_permutation_merges_in_send_order,
};
use anyhow::Result;
use fluxion_rx::ordered_merge::ordered_merge::OrderedMergeExt;
use fluxion_test_utils::helpers::{test_channel, unwrap_value};
use fluxion_test_utils::sequenced::Sequenced;
use fluxion_test_utils::test_data::TestData;
use fluxion_test_utils::test_stream_ext::TestStreamExt;
use tokio::spawn;

#[tokio::test]
async fn test_ordered_merge_all_permutations() {
    // Arrange
    let merge: fn(Channels) -> Merged = |streams| Box::pin(streams.ordered_merge());

    // Act & Assert
    assert_every_permutation_merges_in_send_order(merge).await;
}

#[tokio::test]
async fn test_ordered_merge_all_streams_close_simultaneously() -> Result<()> {
    // Arrange
    let (person_tx, person_rx) = test_channel::<Sequenced<TestData>>();
    let (animal_tx, animal_rx) = test_channel::<Sequenced<TestData>>();
    let (plant_tx, plant_rx) = test_channel::<Sequenced<TestData>>();

    let mut results = vec![person_rx, animal_rx, plant_rx].ordered_merge();

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    plant_tx.unbounded_send(Sequenced::new(TestData::plant_rose()))?;

    drop(person_tx);
    drop(animal_tx);
    drop(plant_tx);

    // Assert
    assert_eq!(
        *unwrap_value(Some(results.unwrap_next(100).await)).value(),
        TestData::person_alice()
    );
    assert_eq!(
        *unwrap_value(Some(results.unwrap_next(100).await)).value(),
        TestData::animal_dog()
    );
    assert_eq!(
        *unwrap_value(Some(results.unwrap_next(100).await)).value(),
        TestData::plant_rose()
    );

    results.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_empty_streams() -> Result<()> {
    // Arrange
    let (person_tx, person_rx) = test_channel::<Sequenced<TestData>>();
    let (animal_tx, animal_rx) = test_channel::<Sequenced<TestData>>();
    let (plant_tx, plant_rx) = test_channel::<Sequenced<TestData>>();

    let streams_list = vec![person_rx, animal_rx, plant_rx];
    let mut results = streams_list.ordered_merge();

    // Act
    drop(person_tx);
    drop(animal_tx);
    drop(plant_tx);

    // Assert
    results.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_interleaved_emissions() -> Result<()> {
    // Arrange
    let (person_tx, person_rx) = test_channel::<Sequenced<TestData>>();
    let (animal_tx, animal_rx) = test_channel::<Sequenced<TestData>>();
    let (plant_tx, plant_rx) = test_channel::<Sequenced<TestData>>();

    let mut results = vec![person_rx, animal_rx, plant_rx].ordered_merge();

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(results.unwrap_next(100).await)).value(),
        TestData::person_alice()
    );

    // Act
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(results.unwrap_next(100).await)).value(),
        TestData::animal_dog()
    );

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(results.unwrap_next(100).await)).value(),
        TestData::person_bob()
    );

    // Act
    plant_tx.unbounded_send(Sequenced::new(TestData::plant_rose()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(results.unwrap_next(100).await)).value(),
        TestData::plant_rose()
    );

    // Act
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_spider()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(results.unwrap_next(100).await)).value(),
        TestData::animal_spider()
    );

    // Act
    plant_tx.unbounded_send(Sequenced::new(TestData::plant_sunflower()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(results.unwrap_next(100).await)).value(),
        TestData::plant_sunflower()
    );

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_large_volume() -> Result<()> {
    // Arrange
    let (tx1, rx1) = test_channel::<Sequenced<TestData>>();
    let (tx2, rx2) = test_channel::<Sequenced<TestData>>();

    let mut results = vec![rx1, rx2].ordered_merge();

    // Act
    for _ in 0..500 {
        tx1.unbounded_send(Sequenced::new(TestData::person_alice()))?;
        tx2.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    }

    // Assert
    let mut count = 0;

    for _ in 0..500 {
        let item = unwrap_value(Some(results.unwrap_next(100).await));
        assert_eq!(*item.value(), TestData::person_alice());
        count += 1;

        let item = unwrap_value(Some(results.unwrap_next(100).await));
        assert_eq!(*item.value(), TestData::animal_dog());
        count += 1;
    }

    assert_eq!(count, 1000);

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_maximum_concurrent_streams() -> Result<()> {
    let num_concurrent = 50;
    let mut handles = Vec::new();

    for _i in 0..num_concurrent {
        let handle = spawn(async move {
            // Arrange
            let (tx1, rx1) = test_channel::<Sequenced<TestData>>();
            let (tx2, rx2) = test_channel::<Sequenced<TestData>>();
            let (tx3, rx3) = test_channel::<Sequenced<TestData>>();

            let mut results = vec![rx1, rx2, rx3].ordered_merge();

            // Act
            tx1.unbounded_send(Sequenced::new(TestData::person_alice()))
                .unwrap();
            tx2.unbounded_send(Sequenced::new(TestData::animal_dog()))
                .unwrap();
            tx3.unbounded_send(Sequenced::new(TestData::plant_rose()))
                .unwrap();

            // Assert
            assert_eq!(
                *unwrap_value(Some(results.unwrap_next(100).await)).value(),
                TestData::person_alice()
            );
            assert_eq!(
                *unwrap_value(Some(results.unwrap_next(100).await)).value(),
                TestData::animal_dog()
            );
            assert_eq!(
                *unwrap_value(Some(results.unwrap_next(100).await)).value(),
                TestData::plant_rose()
            );

            let (tx4, rx4) = test_channel::<Sequenced<TestData>>();
            let (tx5, rx5) = test_channel::<Sequenced<TestData>>();

            let mut results2 = vec![rx4, rx5].ordered_merge();

            // Act
            tx4.unbounded_send(Sequenced::new(TestData::person_bob()))
                .unwrap();

            // Assert
            assert_eq!(
                *unwrap_value(Some(results2.unwrap_next(100).await)).value(),
                TestData::person_bob()
            );

            // Act
            tx5.unbounded_send(Sequenced::new(TestData::person_charlie()))
                .unwrap();

            // Assert
            assert_eq!(
                *unwrap_value(Some(results2.unwrap_next(100).await)).value(),
                TestData::person_charlie()
            );
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.await.unwrap();
    }

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_one_empty_stream() -> Result<()> {
    // Arrange
    let (person_tx, person_rx) = test_channel::<Sequenced<TestData>>();
    let (animal_tx, animal_rx) = test_channel::<Sequenced<TestData>>();
    let (plant_tx, plant_rx) = test_channel::<Sequenced<TestData>>();

    let streams_list = vec![person_rx, animal_rx, plant_rx];
    let mut results = streams_list.ordered_merge();

    // Act
    drop(animal_tx);
    person_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(results.unwrap_next(100).await)).value(),
        TestData::person_alice()
    );

    // Act
    plant_tx.unbounded_send(Sequenced::new(TestData::plant_rose()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(results.unwrap_next(100).await)).value(),
        TestData::plant_rose()
    );

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(results.unwrap_next(100).await)).value(),
        TestData::person_bob()
    );

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_one_stream_closes_midway_three_streams() -> Result<()> {
    // Arrange
    let (person_tx, person_rx) = test_channel::<Sequenced<TestData>>();
    let (animal_tx, animal_rx) = test_channel::<Sequenced<TestData>>();
    let (plant_tx, plant_rx) = test_channel::<Sequenced<TestData>>();

    let mut results = vec![person_rx, animal_rx, plant_rx].ordered_merge();

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(results.unwrap_next(100).await)).value(),
        TestData::person_alice()
    );

    // Act
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(results.unwrap_next(100).await)).value(),
        TestData::animal_dog()
    );

    // Act
    plant_tx.unbounded_send(Sequenced::new(TestData::plant_rose()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(results.unwrap_next(100).await)).value(),
        TestData::plant_rose()
    );

    drop(plant_tx);

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(results.unwrap_next(100).await)).value(),
        TestData::person_bob()
    );

    // Act
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_spider()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(results.unwrap_next(100).await)).value(),
        TestData::animal_spider()
    );

    // Act
    drop(person_tx);
    drop(animal_tx);

    // Assert
    results.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_single_stream() -> Result<()> {
    // Arrange
    let (tx, rx) = test_channel::<Sequenced<TestData>>();
    let mut ordered_stream = vec![rx].ordered_merge();

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(ordered_stream.unwrap_next(100).await)).value(),
        TestData::person_alice()
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(ordered_stream.unwrap_next(100).await)).value(),
        TestData::person_bob()
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(ordered_stream.unwrap_next(100).await)).value(),
        TestData::person_charlie()
    );

    Ok(())
}

#[tokio::test]
async fn test_ordered_merge_stream_completes_early() -> Result<()> {
    // Arrange
    let (person_tx, person_rx) = test_channel::<Sequenced<TestData>>();
    let (animal_tx, animal_rx) = test_channel::<Sequenced<TestData>>();

    let mut results = vec![person_rx, animal_rx].ordered_merge();

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    drop(person_tx);
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_spider()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(results.unwrap_next(100).await)).value(),
        TestData::person_alice()
    );
    assert_eq!(
        *unwrap_value(Some(results.unwrap_next(100).await)).value(),
        TestData::animal_dog()
    );
    assert_eq!(
        *unwrap_value(Some(results.unwrap_next(100).await)).value(),
        TestData::animal_spider()
    );

    drop(animal_tx);
    results.assert_ended(500).await;
    Ok(())
}

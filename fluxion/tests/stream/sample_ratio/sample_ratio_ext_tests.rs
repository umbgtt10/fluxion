// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::stream::sample_ratio::sample_ratio_ext::SampleRatioExt;
use fluxion_test_utils::helpers::{test_channel, test_channel_with_errors, unwrap_value};
use fluxion_test_utils::person::Person;
use fluxion_test_utils::sequenced::Sequenced;
use fluxion_test_utils::test_data::TestData;
use fluxion_test_utils::test_stream_ext::TestStreamExt;

#[tokio::test]
async fn test_chained_sample_ratios() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let mut result = stream.sample_ratio(1.0, 42).sample_ratio(1.0, 99);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(result.unwrap_next(500).await)).value(),
        &TestData::person_alice()
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(result.unwrap_next(500).await)).value(),
        &TestData::person_bob()
    );

    Ok(())
}

#[tokio::test]
async fn test_chained_sample_ratios_with_errors() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.sample_ratio(1.0, 42).sample_ratio(1.0, 99);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(result.unwrap_next(500).await)).value(),
        &TestData::person_alice()
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("test error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(500).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(result.unwrap_next(500).await)).value(),
        &TestData::person_bob()
    );

    Ok(())
}

#[tokio::test]
async fn test_chained_sample_ratios_zero_in_chain() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream.sample_ratio(1.0, 42).sample_ratio(0.0, 99);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    result.assert_no_element_emitted(500).await;

    Ok(())
}

#[tokio::test]
async fn test_complex_pipeline_with_multiple_errors() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream
        .filter_ordered(|item| matches!(item, TestData::Person(_)))
        .sample_ratio(1.0, 42)
        .map_ordered(|item: Sequenced<TestData>| {
            Sequenced::new(match item.into_inner() {
                TestData::Person(p) => TestData::Person(Person {
                    name: format!("Pipeline: {}", p.name),
                    ..p
                }),
                other => other,
            })
        });

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::animal_dog())))?;

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("test error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(500).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;

    // Assert
    assert!(matches!(
        &unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::Person(p) if p.name.starts_with("Pipeline: ")
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("test error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(500).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?;

    // Assert
    assert!(matches!(
        &unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::Person(p) if p.name.starts_with("Pipeline: ")
    ));

    Ok(())
}

#[tokio::test]
async fn test_sample_ratio_after_filter_ordered() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let mut result = stream
        .filter_ordered(|item| matches!(item, TestData::Person(_)))
        .sample_ratio(1.0, 42);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(result.unwrap_next(500).await)).value(),
        &TestData::person_alice()
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(result.unwrap_next(500).await)).value(),
        &TestData::person_bob()
    );

    Ok(())
}

#[tokio::test]
async fn test_sample_ratio_after_filter_ordered_with_errors() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream
        .filter_ordered(|item| matches!(item, TestData::Person(_)))
        .sample_ratio(1.0, 42);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(result.unwrap_next(500).await)).value(),
        &TestData::person_alice()
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("test error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(500).await,
        StreamItem::Error(e) if e.to_string().contains("test error")
    ),);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(result.unwrap_next(500).await)).value(),
        &TestData::person_bob()
    );

    Ok(())
}

#[tokio::test]
async fn test_sample_ratio_after_map_ordered() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let mut result = stream
        .map_ordered(|item: Sequenced<TestData>| {
            Sequenced::new(match item.into_inner() {
                TestData::Person(p) => TestData::Person(Person {
                    name: format!("Dr. {}", p.name),
                    ..p
                }),
                other => other,
            })
        })
        .sample_ratio(1.0, 42);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert!(matches!(
        &unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::Person(p) if p.name.starts_with("Dr. ")
    ));

    Ok(())
}

#[tokio::test]
async fn test_sample_ratio_before_filter_ordered() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let mut result = stream
        .sample_ratio(1.0, 42)
        .filter_ordered(|item| matches!(item, TestData::Person(_)));

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(result.unwrap_next(500).await)).value(),
        &TestData::person_alice()
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(result.unwrap_next(500).await)).value(),
        &TestData::person_bob()
    );

    Ok(())
}

#[tokio::test]
async fn test_sample_ratio_before_filter_ordered_with_errors() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream
        .sample_ratio(1.0, 42)
        .filter_ordered(|item| matches!(item, TestData::Person(_)));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(result.unwrap_next(500).await)).value(),
        &TestData::person_alice()
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("test error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(500).await,
        StreamItem::Error(e) if e.to_string().contains("test error")
    ),);

    Ok(())
}

#[tokio::test]
async fn test_sample_ratio_before_map_ordered() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let mut result = stream
        .sample_ratio(1.0, 42)
        .map_ordered(|item: Sequenced<TestData>| {
            Sequenced::new(match item.into_inner() {
                TestData::Person(p) => TestData::Person(Person {
                    name: format!("Sampled {}", p.name),
                    ..p
                }),
                other => other,
            })
        });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert!(matches!(
        &unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::Person(p) if p.name.starts_with("Sampled ")
    ));

    Ok(())
}

#[tokio::test]
async fn test_sample_ratio_boundary_values() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel();
    let (tx2, stream2) = test_channel();
    let mut result1 = stream1.sample_ratio(0.0, 42);
    let mut result2 = stream2.sample_ratio(1.0, 42);

    // Act
    tx1.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx2.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    result1.assert_no_element_emitted(500).await;
    assert_eq!(
        *unwrap_value(Some(result2.unwrap_next(500).await)).value(),
        TestData::person_alice()
    );

    Ok(())
}

#[tokio::test]
async fn test_sample_ratio_complex_pipeline() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let mut result = stream
        .filter_ordered(|item| matches!(item, TestData::Person(_)))
        .sample_ratio(1.0, 42)
        .map_ordered(|item: Sequenced<TestData>| {
            Sequenced::new(match item.into_inner() {
                TestData::Person(p) => TestData::Person(Person {
                    name: format!("Pipeline: {}", p.name),
                    ..p
                }),
                other => other,
            })
        });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert!(matches!(
        &unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::Person(p) if p.name.starts_with("Pipeline: ")
    ));

    Ok(())
}

#[tokio::test]
async fn test_sample_ratio_deterministic_with_same_seed() -> Result<()> {
    // Arrange
    let items = vec![
        TestData::person_alice(),
        TestData::person_bob(),
        TestData::person_charlie(),
        TestData::person_dave(),
        TestData::person_diane(),
        TestData::animal_dog(),
        TestData::animal_cat(),
        TestData::animal_bird(),
        TestData::animal_spider(),
        TestData::plant_rose(),
        TestData::plant_fern(),
        TestData::plant_sunflower(),
    ];
    let ratio = 0.5;
    let seed = 12345;

    let (tx1, stream1) = test_channel();
    let (tx2, stream2) = test_channel();
    let mut result1 = stream1.sample_ratio(ratio, seed);
    let mut result2 = stream2.sample_ratio(ratio, seed);

    // Act
    for item in &items {
        tx1.unbounded_send(Sequenced::new(item.clone()))?;
        tx2.unbounded_send(Sequenced::new(item.clone()))?;
    }

    // Assert
    assert_eq!(
        result1
            .unwrap_all(100)
            .await
            .into_iter()
            .map(|s| s.into_inner())
            .collect::<Vec<_>>(),
        result2
            .unwrap_all(100)
            .await
            .into_iter()
            .map(|s| s.into_inner())
            .collect::<Vec<_>>()
    );

    Ok(())
}

#[tokio::test]
async fn test_sample_ratio_different_seeds_produce_different_results() -> Result<()> {
    // Arrange
    let items = vec![
        TestData::person_alice(),
        TestData::person_bob(),
        TestData::person_charlie(),
        TestData::person_dave(),
        TestData::person_diane(),
        TestData::animal_dog(),
        TestData::animal_cat(),
        TestData::animal_bird(),
        TestData::animal_spider(),
        TestData::plant_rose(),
        TestData::plant_fern(),
        TestData::plant_sunflower(),
    ];
    let ratio = 0.5;

    let (tx1, stream1) = test_channel();
    let (tx2, stream2) = test_channel();
    let mut result1 = stream1.sample_ratio(ratio, 111);
    let mut result2 = stream2.sample_ratio(ratio, 222);

    // Act
    for item in &items {
        tx1.unbounded_send(Sequenced::new(item.clone()))?;
        tx2.unbounded_send(Sequenced::new(item.clone()))?;
    }

    // Assert
    assert_ne!(
        result1
            .unwrap_all(100)
            .await
            .into_iter()
            .map(|s| s.into_inner())
            .collect::<Vec<_>>(),
        result2
            .unwrap_all(100)
            .await
            .into_iter()
            .map(|s| s.into_inner())
            .collect::<Vec<_>>()
    );

    Ok(())
}

#[tokio::test]
async fn test_sample_ratio_error_on_empty_stream() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.sample_ratio(0.5, 42);

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("lone error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(500).await,
        StreamItem::Error(e) if e.to_string().contains("lone error")
    ));
    result.assert_no_element_emitted(500).await;

    Ok(())
}

#[tokio::test]
async fn test_sample_ratio_error_preserves_message() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.sample_ratio(1.0, 42);

    // Act
    let error_message = "specific error message";
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(error_message)))?;

    // Assert
    let item = result.unwrap_next(500).await;
    match item {
        StreamItem::Error(e) => {
            let msg = e.to_string();
            assert!(
                msg.contains(error_message),
                "Error message should be preserved. Got: {}",
                msg
            );
        }
        StreamItem::Value(_) => panic!("Expected error, got value"),
    }

    Ok(())
}

#[tokio::test]
async fn test_sample_ratio_error_preserves_through_composition() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream
        .sample_ratio(1.0, 42)
        .filter_ordered(|_: &TestData| true);

    // Act
    let error_message = "specific error message preserved";
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(error_message)))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(500).await,
        StreamItem::Error(e) if e.to_string().contains(error_message)
    ));

    Ok(())
}

#[tokio::test]
async fn test_sample_ratio_interleaved_errors_and_values() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.sample_ratio(1.0, 42);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(result.unwrap_next(500).await)).value(),
        &TestData::person_alice()
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error 1")))?;

    // Assert
    assert!(result.unwrap_next(500).await.is_error());

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(result.unwrap_next(500).await)).value(),
        &TestData::person_bob()
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error 2")))?;

    // Assert
    assert!(result.unwrap_next(500).await.is_error());

    // Act
    tx.unbounded_send(StreamItem::Value(
        Sequenced::new(TestData::person_charlie()),
    ))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(result.unwrap_next(500).await)).value(),
        &TestData::person_charlie()
    );

    Ok(())
}

#[tokio::test]
async fn test_sample_ratio_maintains_determinism_in_composition() -> Result<()> {
    // Arrange
    let items = vec![
        TestData::person_alice(),
        TestData::person_bob(),
        TestData::person_charlie(),
        TestData::person_dave(),
        TestData::person_diane(),
        TestData::animal_dog(),
        TestData::animal_cat(),
        TestData::animal_bird(),
        TestData::plant_rose(),
    ];

    let (tx1, stream1) = test_channel();
    let (tx2, stream2) = test_channel();
    let mut result1 = stream1
        .filter_ordered(|item| matches!(item, TestData::Person(_)))
        .sample_ratio(0.5, 12345);
    let mut result2 = stream2
        .filter_ordered(|item| matches!(item, TestData::Person(_)))
        .sample_ratio(0.5, 12345);

    // Act
    for item in &items {
        tx1.unbounded_send(Sequenced::new(item.clone()))?;
        tx2.unbounded_send(Sequenced::new(item.clone()))?;
    }

    // Assert
    assert_eq!(
        result1
            .unwrap_all(100)
            .await
            .into_iter()
            .map(|s| s.into_inner())
            .collect::<Vec<_>>(),
        result2
            .unwrap_all(100)
            .await
            .into_iter()
            .map(|s| s.into_inner())
            .collect::<Vec<_>>(),
    );

    Ok(())
}

#[tokio::test]
async fn test_sample_ratio_multiple_errors_pass_through() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.sample_ratio(0.5, 42);

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error 1")))?;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error 2")))?;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error 3")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(500).await,
        StreamItem::Error(e) if e.to_string().contains("error 1")
    ),);

    assert!(matches!(
        result.unwrap_next(500).await,
        StreamItem::Error(e) if e.to_string().contains("error 2")
    ),);

    assert!(matches!(
        result.unwrap_next(500).await,
        StreamItem::Error(e) if e.to_string().contains("error 3")
    ),);

    Ok(())
}

#[tokio::test]
async fn test_sample_ratio_one_emits_all() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let mut result = stream.sample_ratio(1.0, 42);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(result.unwrap_next(500).await)).value(),
        &TestData::person_alice()
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(result.unwrap_next(500).await)).value(),
        &TestData::animal_dog()
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::plant_rose()))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(result.unwrap_next(500).await)).value(),
        &TestData::plant_rose()
    );

    Ok(())
}

#[tokio::test]
#[should_panic(expected = "ratio must be between 0.0 and 1.0")]
async fn test_sample_ratio_panics_on_greater_than_one() {
    // Arrange
    let (_, stream) = test_channel::<Sequenced<TestData>>();

    // Act & Assert
    let _ = stream.sample_ratio(1.1, 42);
}

#[tokio::test]
#[should_panic(expected = "ratio must be between 0.0 and 1.0")]
async fn test_sample_ratio_panics_on_negative() {
    // Arrange
    let (_, stream) = test_channel::<Sequenced<TestData>>();

    // Act & Assert
    let _ = stream.sample_ratio(-0.1, 42);
}

#[tokio::test]
async fn test_sample_ratio_passes_through_errors_with_ratio_one() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.sample_ratio(1.0, 42);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(result.unwrap_next(500).await)).value(),
        &TestData::person_alice()
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("test error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(500).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(result.unwrap_next(500).await)).value(),
        &TestData::person_bob()
    );

    Ok(())
}

#[tokio::test]
async fn test_sample_ratio_passes_through_errors_with_ratio_zero() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.sample_ratio(0.0, 42);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("test error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(500).await,
        StreamItem::Error(_)
    ),);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "another error",
    )))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(500).await,
        StreamItem::Error(e) if e.to_string().contains("another error")
    ),);

    Ok(())
}

#[tokio::test]
async fn test_sample_ratio_preserves_item_order() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let mut result = stream.sample_ratio(1.0, 42);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::person_alice()
    );
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::person_bob()
    );
    assert_eq!(
        *unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::person_charlie()
    );

    Ok(())
}

#[tokio::test]
async fn test_sample_ratio_send_dropped_empty_stream() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream.sample_ratio(0.5, 42);

    // Act
    drop(tx);

    // Assert
    result.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_sample_ratio_with_map_ordered_and_errors() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream
        .sample_ratio(1.0, 42)
        .map_ordered(|item: Sequenced<TestData>| {
            Sequenced::new(match item.into_inner() {
                TestData::Person(p) => TestData::Person(Person {
                    name: format!("Mapped: {}", p.name),
                    ..p
                }),
                other => other,
            })
        });

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;

    // Assert
    assert!(matches!(
        &unwrap_value(Some(result.unwrap_next(500).await)).value(),
        TestData::Person(p) if p.name.starts_with("Mapped: ")
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("test error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(500).await,
        StreamItem::Error(_)
    ));

    Ok(())
}

#[tokio::test]
async fn test_sample_ratio_zero_emits_nothing() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream.sample_ratio(0.0, 42);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    result.assert_no_element_emitted(500).await;

    Ok(())
}

#[tokio::test]
async fn test_sample_ratio_zero_still_passes_errors_in_composition() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream
        .sample_ratio(0.0, 42)
        .filter_ordered(|_: &TestData| true);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("test error")))?;

    // Assert
    assert!(matches!(
        result.unwrap_next(500).await,
        StreamItem::Error(_)
    ));

    Ok(())
}

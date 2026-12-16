// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::fluxion_mutex::Mutex;
use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::stream::tap::tap_ext::TapExt;
use fluxion_test_utils::helpers::{
    assert_no_element_emitted, test_channel, test_channel_with_errors, unwrap_stream, unwrap_value,
};
use fluxion_test_utils::person::Person;
use fluxion_test_utils::sequenced::Sequenced;
use fluxion_test_utils::test_data::{
    animal_bird, animal_cat, animal_dog, person_alice, person_bob, person_charlie, plant_rose,
    TestData,
};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[tokio::test]
async fn test_chained_taps_with_errors() -> Result<()> {
    // Arrange
    let counter1 = Arc::new(AtomicUsize::new(0));
    let counter1_clone = counter1.clone();
    let counter2 = Arc::new(AtomicUsize::new(0));
    let counter2_clone = counter2.clone();

    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream
        .tap(move |_| {
            counter1_clone.fetch_add(1, Ordering::SeqCst);
        })
        .tap(move |_| {
            counter2_clone.fetch_add(1, Ordering::SeqCst);
        });

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_alice())))?;
    unwrap_stream(&mut result, 500).await;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error")))?;
    unwrap_stream(&mut result, 500).await;
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_bob())))?;
    unwrap_stream(&mut result, 500).await;

    // Assert
    assert_eq!(counter1.load(Ordering::SeqCst), 2);
    assert_eq!(counter2.load(Ordering::SeqCst), 2);

    Ok(())
}

#[tokio::test]
async fn test_complex_pipeline_with_multiple_errors() -> Result<()> {
    // Arrange
    let counter_before_filter = Arc::new(AtomicUsize::new(0));
    let counter_before_filter_clone = counter_before_filter.clone();
    let counter_after_map = Arc::new(AtomicUsize::new(0));
    let counter_after_map_clone = counter_after_map.clone();

    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream
        .tap(move |_| {
            counter_before_filter_clone.fetch_add(1, Ordering::SeqCst);
        })
        .filter_ordered(|item| matches!(item, TestData::Person(_)))
        .map_ordered(|item: Sequenced<TestData>| {
            Sequenced::new(match item.into_inner() {
                TestData::Person(p) => TestData::Person(Person {
                    name: format!("Pipeline: {}", p.name),
                    ..p
                }),
                other => other,
            })
        })
        .tap(move |_| {
            counter_after_map_clone.fetch_add(1, Ordering::SeqCst);
        });

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error 1")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 500).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_alice())))?;

    // Assert
    assert!(matches!(
        &unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        TestData::Person(p) if p.name.starts_with("Pipeline: ")
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error 2")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 500).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_bob())))?;

    // Assert
    assert!(matches!(
        &unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        TestData::Person(p) if p.name.starts_with("Pipeline: ")
    ));
    assert_eq!(counter_before_filter.load(Ordering::SeqCst), 2);
    assert_eq!(counter_after_map.load(Ordering::SeqCst), 2);

    Ok(())
}

#[tokio::test]
async fn test_multiple_taps_in_pipeline() -> Result<()> {
    // Arrange
    let counter1 = Arc::new(AtomicUsize::new(0));
    let counter1_clone = counter1.clone();
    let counter2 = Arc::new(AtomicUsize::new(0));
    let counter2_clone = counter2.clone();
    let counter3 = Arc::new(AtomicUsize::new(0));
    let counter3_clone = counter3.clone();

    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream
        .tap(move |_| {
            counter1_clone.fetch_add(1, Ordering::SeqCst);
        })
        .filter_ordered(|item| matches!(item, TestData::Person(_)))
        .tap(move |_| {
            counter2_clone.fetch_add(1, Ordering::SeqCst);
        })
        .map_ordered(|item: Sequenced<TestData>| item)
        .tap(move |_| {
            counter3_clone.fetch_add(1, Ordering::SeqCst);
        });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;
    unwrap_stream(&mut result, 500).await;
    tx.unbounded_send(Sequenced::new(animal_dog()))?;
    tx.unbounded_send(Sequenced::new(person_bob()))?;
    unwrap_stream(&mut result, 500).await;

    // Assert
    assert_eq!(counter1.load(Ordering::SeqCst), 3);
    assert_eq!(counter2.load(Ordering::SeqCst), 2);
    assert_eq!(counter3.load(Ordering::SeqCst), 2);

    Ok(())
}

#[tokio::test]
async fn test_tap_after_filter_ordered() -> Result<()> {
    // Arrange
    let counter = Arc::new(AtomicUsize::new(0));
    let counter_clone = counter.clone();

    let (tx, stream) = test_channel();
    let mut result = stream
        .filter_ordered(|item| matches!(item, TestData::Person(_)))
        .tap(move |_| {
            counter_clone.fetch_add(1, Ordering::SeqCst);
        });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;
    unwrap_stream(&mut result, 500).await;
    tx.unbounded_send(Sequenced::new(animal_dog()))?;
    tx.unbounded_send(Sequenced::new(person_bob()))?;
    unwrap_stream(&mut result, 500).await;

    // Assert
    assert_eq!(counter.load(Ordering::SeqCst), 2);

    Ok(())
}

#[tokio::test]
async fn test_tap_after_filter_ordered_with_errors() -> Result<()> {
    // Arrange
    let counter = Arc::new(AtomicUsize::new(0));
    let counter_clone = counter.clone();

    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream
        .filter_ordered(|item| matches!(item, TestData::Person(_)))
        .tap(move |_| {
            counter_clone.fetch_add(1, Ordering::SeqCst);
        });

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_alice())))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        &person_alice()
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("test error")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 500).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_bob())))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        &person_bob()
    );

    assert_eq!(counter.load(Ordering::SeqCst), 2);

    Ok(())
}

#[tokio::test]
async fn test_tap_after_map_ordered() -> Result<()> {
    // Arrange
    let observed = Arc::new(Mutex::new(Vec::new()));
    let observed_clone = observed.clone();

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
        .tap(move |value| {
            observed_clone.lock().push(value.clone());
        });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;
    unwrap_stream(&mut result, 500).await;

    // Assert
    assert!(matches!(
        &observed.lock()[0],
        TestData::Person(p) if p.name.starts_with("Dr. ")
    ));

    Ok(())
}

#[tokio::test]
async fn test_tap_before_filter_ordered() -> Result<()> {
    // Arrange
    let counter = Arc::new(AtomicUsize::new(0));
    let counter_clone = counter.clone();

    let (tx, stream) = test_channel();
    let mut result = stream
        .tap(move |_| {
            counter_clone.fetch_add(1, Ordering::SeqCst);
        })
        .filter_ordered(|item| matches!(item, TestData::Person(_)));

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;
    unwrap_stream(&mut result, 500).await;
    tx.unbounded_send(Sequenced::new(animal_dog()))?;
    tx.unbounded_send(Sequenced::new(person_bob()))?;
    unwrap_stream(&mut result, 500).await;

    // Assert
    assert_eq!(counter.load(Ordering::SeqCst), 3);

    Ok(())
}

#[tokio::test]
async fn test_tap_before_filter_ordered_with_errors() -> Result<()> {
    // Arrange
    let counter = Arc::new(AtomicUsize::new(0));
    let counter_clone = counter.clone();

    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream
        .tap(move |_| {
            counter_clone.fetch_add(1, Ordering::SeqCst);
        })
        .filter_ordered(|item| matches!(item, TestData::Person(_)));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_alice())))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        &person_alice()
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("test error")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 500).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_bob())))?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        &person_bob()
    );

    assert_eq!(counter.load(Ordering::SeqCst), 2);

    Ok(())
}

#[tokio::test]
async fn test_tap_before_map_ordered() -> Result<()> {
    // Arrange
    let observed = Arc::new(Mutex::new(Vec::new()));
    let observed_clone = observed.clone();

    let (tx, stream) = test_channel();
    let mut result = stream
        .tap(move |value: &TestData| {
            observed_clone.lock().push(value.clone());
        })
        .map_ordered(|item: Sequenced<TestData>| {
            Sequenced::new(match item.into_inner() {
                TestData::Person(p) => TestData::Person(Person {
                    name: format!("Dr. {}", p.name),
                    ..p
                }),
                other => other,
            })
        });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    assert!(matches!(
        &unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        TestData::Person(p) if p.name.starts_with("Dr. ")
    ));
    assert_eq!(observed.lock()[0], person_alice());

    Ok(())
}

#[tokio::test]
async fn test_tap_chained_taps() -> Result<()> {
    // Arrange
    let counter1 = Arc::new(AtomicUsize::new(0));
    let counter1_clone = counter1.clone();
    let counter2 = Arc::new(AtomicUsize::new(0));
    let counter2_clone = counter2.clone();

    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream
        .tap(move |_| {
            counter1_clone.fetch_add(1, Ordering::SeqCst);
        })
        .tap(move |_| {
            counter2_clone.fetch_add(1, Ordering::SeqCst);
        });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;
    unwrap_stream(&mut result, 500).await;
    tx.unbounded_send(Sequenced::new(person_bob()))?;
    unwrap_stream(&mut result, 500).await;

    // Assert
    assert_eq!(counter1.load(Ordering::SeqCst), 2);
    assert_eq!(counter2.load(Ordering::SeqCst), 2);

    Ok(())
}

#[tokio::test]
async fn test_tap_complex_pipeline() -> Result<()> {
    // Arrange
    let observed_before_filter = Arc::new(Mutex::new(Vec::new()));
    let observed_before_filter_clone = observed_before_filter.clone();
    let observed_after_transform = Arc::new(Mutex::new(Vec::new()));
    let observed_after_transform_clone = observed_after_transform.clone();

    let (tx, stream) = test_channel();
    let mut result = stream
        .tap(move |value: &TestData| {
            observed_before_filter_clone.lock().push(value.clone());
        })
        .filter_ordered(|item| matches!(item, TestData::Person(_)))
        .map_ordered(|item: Sequenced<TestData>| {
            Sequenced::new(match item.into_inner() {
                TestData::Person(p) => TestData::Person(Person {
                    name: p.name.to_uppercase(),
                    ..p
                }),
                other => other,
            })
        })
        .tap(move |value: &TestData| {
            observed_after_transform_clone.lock().push(value.clone());
        });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;
    tx.unbounded_send(Sequenced::new(person_bob()))?;
    drop(tx);
    unwrap_stream(&mut result, 500).await;
    unwrap_stream(&mut result, 500).await;

    // Assert
    assert_eq!(
        *observed_before_filter.lock(),
        [person_alice(), person_bob()]
    );

    assert_eq!(observed_after_transform.lock().len(), 2);

    assert!(matches!(
        &observed_after_transform.lock()[0],
        TestData::Person(p) if p.name == p.name.to_uppercase()
    ));

    Ok(())
}

#[tokio::test]
async fn test_tap_empty_stream() -> Result<()> {
    // Arrange
    let counter = Arc::new(AtomicUsize::new(0));
    let counter_clone = counter.clone();

    let (_tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream.tap(move |_| {
        counter_clone.fetch_add(1, Ordering::SeqCst);
    });

    // Act & Assert
    assert_no_element_emitted(&mut result, 500).await;
    assert_eq!(counter.load(Ordering::SeqCst), 0);

    Ok(())
}

#[tokio::test]
async fn test_tap_error_preserves_message() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.tap(|_| {});

    // Act
    let error_message = "specific error message to preserve";
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(error_message)))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 500).await,
        StreamItem::Error(e) if e.to_string().contains(error_message)
    ));

    Ok(())
}

#[tokio::test]
async fn test_tap_error_preserves_through_composition() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.tap(|_| {}).filter_ordered(|_: &TestData| true);

    // Act
    let error_message = "specific error message preserved";
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(error_message)))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 500).await,
        StreamItem::Error(e) if e.to_string().contains(error_message)
    ));

    Ok(())
}

#[tokio::test]
async fn test_tap_interleaved_values_and_errors() -> Result<()> {
    // Arrange
    let counter = Arc::new(AtomicUsize::new(0));
    let counter_clone = counter.clone();

    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.tap(move |_| {
        counter_clone.fetch_add(1, Ordering::SeqCst);
    });

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_alice())))?;
    unwrap_stream(&mut result, 500).await;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error 1")))?;
    unwrap_stream(&mut result, 500).await;
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_bob())))?;
    unwrap_stream(&mut result, 500).await;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error 2")))?;
    unwrap_stream(&mut result, 500).await;
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_charlie())))?;
    unwrap_stream(&mut result, 500).await;

    // Assert
    assert_eq!(counter.load(Ordering::SeqCst), 3);

    Ok(())
}

#[tokio::test]
async fn test_tap_maintains_order() -> Result<()> {
    // Arrange
    let observed = Arc::new(Mutex::new(Vec::new()));
    let observed_clone = observed.clone();

    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream.tap(move |value| {
        observed_clone.lock().push(value.clone());
    });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;
    tx.unbounded_send(Sequenced::new(person_bob()))?;
    tx.unbounded_send(Sequenced::new(person_charlie()))?;

    unwrap_stream(&mut result, 500).await;
    unwrap_stream(&mut result, 500).await;
    unwrap_stream(&mut result, 500).await;

    // Assert
    assert_eq!(
        *observed.lock(),
        [person_alice(), person_bob(), person_charlie()]
    );

    Ok(())
}

#[tokio::test]
async fn test_tap_multiple_errors_pass_through() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.tap(|_| {});

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error 1")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 500).await,
        StreamItem::Error(e) if e.to_string().contains("error 1")
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error 2")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 500).await,
        StreamItem::Error(e) if e.to_string().contains("error 2")
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error 3")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 500).await,
        StreamItem::Error(e) if e.to_string().contains("error 3")
    ));

    Ok(())
}

#[tokio::test]
async fn test_tap_multiple_types() -> Result<()> {
    // Arrange
    let observed = Arc::new(Mutex::new(Vec::new()));
    let observed_clone = observed.clone();

    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream.tap(move |value| {
        observed_clone.lock().push(value.clone());
    });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;
    unwrap_stream(&mut result, 500).await;
    tx.unbounded_send(Sequenced::new(animal_cat()))?;
    unwrap_stream(&mut result, 500).await;
    tx.unbounded_send(Sequenced::new(animal_bird()))?;
    unwrap_stream(&mut result, 500).await;

    // Assert
    assert!(matches!(
        *observed.lock().as_slice(),
        [
            TestData::Person(_),
            TestData::Animal(_),
            TestData::Animal(_)
        ]
    ));

    Ok(())
}

#[tokio::test]
async fn test_tap_not_called_for_errors() -> Result<()> {
    // Arrange
    let counter = Arc::new(AtomicUsize::new(0));
    let counter_clone = counter.clone();

    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.tap(move |_| {
        counter_clone.fetch_add(1, Ordering::SeqCst);
    });

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_alice())))?;
    unwrap_stream(&mut result, 500).await;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("test error")))?;
    unwrap_stream(&mut result, 500).await;
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_bob())))?;
    unwrap_stream(&mut result, 500).await;

    // Assert
    assert_eq!(counter.load(Ordering::SeqCst), 2);

    Ok(())
}

#[tokio::test]
async fn test_tap_only_errors() -> Result<()> {
    // Arrange
    let counter = Arc::new(AtomicUsize::new(0));
    let counter_clone = counter.clone();

    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.tap(move |_| {
        counter_clone.fetch_add(1, Ordering::SeqCst);
    });

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error 1")))?;
    unwrap_stream(&mut result, 500).await;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error 2")))?;
    unwrap_stream(&mut result, 500).await;

    // Assert
    assert_eq!(counter.load(Ordering::SeqCst), 0);

    Ok(())
}

#[tokio::test]
async fn test_tap_passes_through_errors() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream.tap(|_| {});

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_alice())))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        person_alice()
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("test error")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 500).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_bob())))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        person_bob()
    );

    Ok(())
}

#[tokio::test]
async fn test_tap_preserves_timestamps() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let mut result = stream.tap(|_| {});

    // Act
    let item1 = Sequenced::new(person_alice());
    let timestamp1 = item1.timestamp();
    tx.unbounded_send(item1)?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 500).await)).timestamp(),
        timestamp1
    );

    // Act
    let item2 = Sequenced::new(person_bob());
    let timestamp2 = item2.timestamp();
    tx.unbounded_send(item2)?;

    // Assert
    assert_eq!(
        unwrap_value(Some(unwrap_stream(&mut result, 500).await)).timestamp(),
        timestamp2
    );

    Ok(())
}

#[tokio::test]
async fn test_tap_receives_correct_values() -> Result<()> {
    // Arrange
    let observed = Arc::new(Mutex::new(Vec::new()));
    let observed_clone = observed.clone();

    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream.tap(move |value| {
        observed_clone.lock().push(value.clone());
    });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;
    unwrap_stream(&mut result, 500).await;

    tx.unbounded_send(Sequenced::new(animal_dog()))?;
    unwrap_stream(&mut result, 500).await;

    tx.unbounded_send(Sequenced::new(plant_rose()))?;
    unwrap_stream(&mut result, 500).await;

    // Assert
    assert_eq!(
        *observed.lock(),
        [person_alice(), animal_dog(), plant_rose()]
    );

    Ok(())
}

#[tokio::test]
async fn test_tap_side_effect_called_for_each_value() -> Result<()> {
    // Arrange
    let counter = Arc::new(AtomicUsize::new(0));
    let counter_clone = counter.clone();

    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream.tap(move |_| {
        counter_clone.fetch_add(1, Ordering::SeqCst);
    });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;
    unwrap_stream(&mut result, 500).await;
    tx.unbounded_send(Sequenced::new(person_bob()))?;
    unwrap_stream(&mut result, 500).await;
    tx.unbounded_send(Sequenced::new(person_charlie()))?;
    unwrap_stream(&mut result, 500).await;

    // Assert
    assert_eq!(counter.load(Ordering::SeqCst), 3);

    Ok(())
}

#[tokio::test]
async fn test_tap_values_pass_through_unchanged() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel();
    let mut result = stream.tap(|_| {});

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        person_alice()
    );

    // Act
    tx.unbounded_send(Sequenced::new(animal_dog()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        animal_dog()
    );

    // Act
    tx.unbounded_send(Sequenced::new(plant_rose()))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        plant_rose()
    );

    Ok(())
}

#[tokio::test]
async fn test_tap_with_filter_that_blocks_all() -> Result<()> {
    // Arrange
    let counter = Arc::new(AtomicUsize::new(0));
    let counter_clone = counter.clone();

    let (tx, stream) = test_channel::<Sequenced<TestData>>();
    let mut result = stream.filter_ordered(|_| false).tap(move |_| {
        counter_clone.fetch_add(1, Ordering::SeqCst);
    });

    // Act
    tx.unbounded_send(Sequenced::new(person_alice()))?;
    tx.unbounded_send(Sequenced::new(person_bob()))?;
    tx.unbounded_send(Sequenced::new(person_charlie()))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;
    assert_eq!(counter.load(Ordering::SeqCst), 0);

    Ok(())
}

#[tokio::test]
async fn test_tap_with_map_ordered_and_errors() -> Result<()> {
    // Arrange
    let observed = Arc::new(Mutex::new(Vec::new()));
    let observed_clone = observed.clone();

    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let mut result = stream
        .tap(move |value| {
            observed_clone.lock().push(value.clone());
        })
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
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_alice())))?;

    // Assert
    assert!(matches!(
        &unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        TestData::Person(p) if p.name.starts_with("Mapped: ")
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("test error")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 500).await,
        StreamItem::Error(_)
    ));

    assert_eq!(*observed.lock(), [person_alice()]);

    Ok(())
}

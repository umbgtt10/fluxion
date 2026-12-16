// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::fluxion_mutex::Mutex;
use fluxion_core::fluxion_subject::FluxionSubject;
use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::runtime::mutex_like::MutexLike;
use fluxion_rx::stream::combine_latest::combine_latest_ext::CombineLatestExt;
use fluxion_rx::stream::combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt;
use fluxion_rx::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::stream::on_error::on_error_ext::OnErrorExt;
use fluxion_rx::stream::ordered_merge::ordered_stream_ext::OrderedStreamExt;
use fluxion_rx::stream::scan_ordered::scan_ordered_ext::ScanOrderedExt;
use fluxion_rx::stream::take_latest_when::take_latest_when_ext::TakeLatestWhenExt;
use fluxion_test_utils::helpers::{
    assert_no_element_emitted, assert_stream_ended, test_channel_with_errors, unwrap_stream,
    unwrap_value,
};
use fluxion_test_utils::sequenced::Sequenced;
use fluxion_test_utils::test_data::{
    animal_cat, animal_dog, person_alice, person_bob, person_charlie, person_dave, plant_rose,
    TestData,
};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[tokio::test]
async fn subject_on_error_with_ordered_merge_skips_transient() -> Result<()> {
    // Arrange
    let (tx, err_stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let gate: FluxionSubject<Sequenced<TestData>> = FluxionSubject::new();

    let mut merged = err_stream
        .on_error(|err| err.to_string().contains("transient"))
        .ordered_merge(vec![gate.subscribe().unwrap()]);

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "transient failure",
    )))?;
    gate.send(StreamItem::Value(Sequenced::with_timestamp(
        plant_rose(),
        1,
    )))?;
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        person_bob(),
        2,
    )))?;

    let first = unwrap_stream(&mut merged, 200).await.unwrap().into_inner();

    // Assert
    assert!(matches!(first, TestData::Plant(ref p) if p.species == "Rose"));

    // Act
    let second = unwrap_stream(&mut merged, 200).await.unwrap().into_inner();

    // Assert
    assert!(matches!(second, TestData::Person(ref p) if p.name == "Bob"));
    Ok(())
}

#[tokio::test]
async fn test_on_error_before_ordered_merge_handles_individual_stream_errors() -> Result<()> {
    // Arrange Each stream has its own error handler before merging
    let (tx1, stream1) = test_channel_with_errors::<Sequenced<TestData>>();
    let (tx2, stream2) = test_channel_with_errors::<Sequenced<TestData>>();

    let stream1_errors = Arc::new(Mutex::new(0));
    let stream2_errors = Arc::new(Mutex::new(0));
    let s1_errors_clone = stream1_errors.clone();
    let s2_errors_clone = stream2_errors.clone();

    // Apply on_error to each stream before merging
    let handled_stream1 = stream1.on_error(move |_err| {
        *s1_errors_clone.lock() += 1;
        true // Consume stream1 errors
    });

    let handled_stream2 = stream2.on_error(move |_err| {
        *s2_errors_clone.lock() += 1;
        true // Consume stream2 errors
    });

    let mut result = handled_stream1.ordered_merge(vec![handled_stream2]);

    // Act & Assert
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        person_alice(),
        1,
    )))?;
    let val = unwrap_value(Some(unwrap_stream(&mut result, 500).await));
    assert_eq!(val.value(), &person_alice());

    tx1.unbounded_send(StreamItem::Error(FluxionError::stream_error("s1 error")))?;
    assert_no_element_emitted(&mut result, 100).await;
    assert_eq!(*stream1_errors.lock(), 1);
    assert_eq!(*stream2_errors.lock(), 0);

    tx2.unbounded_send(StreamItem::Error(FluxionError::stream_error("s2 error")))?;
    assert_no_element_emitted(&mut result, 100).await;
    assert_eq!(*stream1_errors.lock(), 1);
    assert_eq!(*stream2_errors.lock(), 1);

    tx2.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        person_bob(),
        2,
    )))?;
    let val = unwrap_value(Some(unwrap_stream(&mut result, 500).await));
    assert_eq!(val.value(), &person_bob());

    Ok(())
}

#[tokio::test]
async fn test_on_error_chain_of_responsibility() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream
        .on_error(|err| err.to_string().contains("validation"))
        .on_error(|err| err.to_string().contains("network"))
        .on_error(|err| err.to_string().contains("timeout"));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "validation failed",
    )))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "network timeout",
    )))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "timeout occurred",
    )))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(1)))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        1
    );

    // Act
    drop(tx);

    // Assert
    assert_stream_ended(&mut result, 500).await;

    Ok(())
}

#[tokio::test]
async fn test_on_error_chain_of_responsibility_through_operators() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let network_errors = Arc::new(Mutex::new(0));
    let validation_errors = Arc::new(Mutex::new(0));
    let other_errors = Arc::new(Mutex::new(0));
    let network_errors_clone = network_errors.clone();
    let validation_errors_clone = validation_errors.clone();
    let other_errors_clone = other_errors.clone();

    let mut stream = stream
        .on_error(move |err| {
            // First handler: network errors
            if err.to_string().contains("network") {
                *network_errors_clone.lock() += 1;
                true
            } else {
                false
            }
        })
        .combine_with_previous()
        .on_error(move |err| {
            // Second handler: validation errors
            if err.to_string().contains("validation") {
                *validation_errors_clone.lock() += 1;
                true
            } else {
                false
            }
        })
        .map_ordered(|with_prev| with_prev.current().clone())
        .filter_ordered(|_| true)
        .on_error(move |_err| {
            // Final catch-all handler
            *other_errors_clone.lock() += 1;
            true
        });

    // Act & Assert - send and verify each item with error handling at each stage
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_alice())))?;
    let val = unwrap_value(Some(unwrap_stream(&mut stream, 500).await));
    assert_eq!(val.value(), &person_alice());

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "network timeout",
    )))?;
    assert_no_element_emitted(&mut stream, 100).await;
    assert_eq!(*network_errors.lock(), 1);
    assert_eq!(*validation_errors.lock(), 0);
    assert_eq!(*other_errors.lock(), 0);

    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_bob())))?;
    let val = unwrap_value(Some(unwrap_stream(&mut stream, 500).await));
    assert_eq!(val.value(), &person_bob());

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "validation failed",
    )))?;
    assert_no_element_emitted(&mut stream, 100).await;
    assert_eq!(*network_errors.lock(), 1);
    assert_eq!(*validation_errors.lock(), 1);
    assert_eq!(*other_errors.lock(), 0);

    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_charlie())))?;
    let val = unwrap_value(Some(unwrap_stream(&mut stream, 500).await));
    assert_eq!(val.value(), &person_charlie());

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "unknown error",
    )))?;
    assert_no_element_emitted(&mut stream, 100).await;
    assert_eq!(*network_errors.lock(), 1);
    assert_eq!(*validation_errors.lock(), 1);
    assert_eq!(*other_errors.lock(), 1);

    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_dave())))?;
    let val = unwrap_value(Some(unwrap_stream(&mut stream, 500).await));
    assert_eq!(val.value(), &person_dave());

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "network connection lost",
    )))?;
    assert_no_element_emitted(&mut stream, 100).await;
    assert_eq!(
        *network_errors.lock(),
        2,
        "Should have handled 2 network errors"
    );
    assert_eq!(
        *validation_errors.lock(),
        1,
        "Should have handled 1 validation error"
    );
    assert_eq!(
        *other_errors.lock(),
        1,
        "Should have handled 1 unknown error"
    );

    Ok(())
}

#[tokio::test]
async fn test_on_error_conditional_based_on_error_content() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.on_error(|err| err.to_string().contains("transient"));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "transient network error",
    )))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "permanent failure",
    )))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(1)))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        1
    );

    // Act
    drop(tx);

    // Assert
    assert_stream_ended(&mut result, 500).await;

    Ok(())
}

#[tokio::test]
async fn test_on_error_consumes_all_errors() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.on_error(|_err| true);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(1)))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        1
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("user error")))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(2)))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        2
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "stream error",
    )))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(3)))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        3
    );

    Ok(())
}

#[tokio::test]
async fn test_on_error_continues_after_consumed_error() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.on_error(|_| true);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(1)))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        1
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error1")))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(2)))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        2
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error2")))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(3)))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        3
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error3")))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(4)))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        4
    );

    // Act
    drop(tx);

    // Assert
    assert_stream_ended(&mut result, 500).await;

    Ok(())
}

#[tokio::test]
async fn test_on_error_empty_pipeline_with_errors() -> Result<()> {
    // Arrange Pipeline that only receives errors, no values
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();

    let errors_count = Arc::new(Mutex::new(0));
    let errors_clone = errors_count.clone();

    let mut result = stream.filter_ordered(|_| true).on_error(move |_| {
        *errors_clone.lock() += 1;
        true
    });

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error 1")))?;
    assert_no_element_emitted(&mut result, 50).await;

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error 2")))?;
    assert_no_element_emitted(&mut result, 50).await;

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error 3")))?;
    assert_no_element_emitted(&mut result, 50).await;

    // Assert
    assert_eq!(*errors_count.lock(), 3);

    // Close stream
    drop(tx);
    assert_stream_ended(&mut result, 500).await;

    Ok(())
}

#[tokio::test]
async fn test_on_error_empty_stream() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.on_error(|_| true);

    // Act & Assert
    drop(tx);

    assert_stream_ended(&mut result, 500).await;

    Ok(())
}

#[tokio::test]
async fn test_on_error_handler_alternating_decision() -> Result<()> {
    // Arrange Handler that alternates between consuming and propagating
    let toggle = Arc::new(AtomicUsize::new(0));
    let toggle_clone = Arc::clone(&toggle);

    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.on_error(move |_err| {
        let count = toggle_clone.fetch_add(1, Ordering::SeqCst);
        count.is_multiple_of(2) // Consume even-numbered calls, propagate odd
    });

    // Act & Assert
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error0")))?;
    assert_no_element_emitted(&mut result, 100).await;

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error1")))?;
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error2")))?;
    assert_no_element_emitted(&mut result, 100).await;

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error3")))?;
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    drop(tx);
    assert_stream_ended(&mut result, 500).await;

    Ok(())
}

#[tokio::test]
async fn test_on_error_handler_always_consumes() -> Result<()> {
    // Arrange Handler that always returns true (always consumes)
    let error_count = Arc::new(AtomicUsize::new(0));
    let error_count_clone = Arc::clone(&error_count);

    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.on_error(move |_| {
        error_count_clone.fetch_add(1, Ordering::SeqCst);
        true
    });

    // Act & Assert
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error1")))?;
    assert_no_element_emitted(&mut result, 100).await;

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error2")))?;
    assert_no_element_emitted(&mut result, 100).await;

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error3")))?;
    assert_no_element_emitted(&mut result, 100).await;

    tx.unbounded_send(StreamItem::Value(Sequenced::new(1)))?;
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        1
    );

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error4")))?;
    assert_no_element_emitted(&mut result, 100).await;

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error5")))?;
    assert_no_element_emitted(&mut result, 100).await;

    drop(tx);
    assert_stream_ended(&mut result, 500).await;

    assert_eq!(error_count.load(Ordering::SeqCst), 5);

    Ok(())
}

#[tokio::test]
async fn test_on_error_handler_decision_based_on_error_content() -> Result<()> {
    // Arrange Handler that makes different decisions based on error content
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.on_error(|err| {
        let msg = err.to_string();
        // Consume: transient, retry, timeout
        // Propagate: fatal, permanent, critical
        msg.contains("transient") || msg.contains("retry") || msg.contains("timeout")
    });

    // Act & Assert
    tx.unbounded_send(StreamItem::Value(Sequenced::new(1)))?;
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        1
    );

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "transient network error",
    )))?;
    assert_no_element_emitted(&mut result, 100).await;

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "fatal: database corrupted",
    )))?;
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "retry: connection reset",
    )))?;
    assert_no_element_emitted(&mut result, 100).await;

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "permanent: resource not found",
    )))?;
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "timeout: operation timed out",
    )))?;
    assert_no_element_emitted(&mut result, 100).await;

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "critical: out of memory",
    )))?;
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    tx.unbounded_send(StreamItem::Value(Sequenced::new(2)))?;
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        2
    );

    drop(tx);
    assert_stream_ended(&mut result, 500).await;

    Ok(())
}

#[tokio::test]
async fn test_on_error_handler_never_consumes() -> Result<()> {
    // Arrange Handler that always returns false (never consumes)
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.on_error(|_| false);

    // Act & Assert
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error1")))?;
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error2")))?;
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    tx.unbounded_send(StreamItem::Value(Sequenced::new(1)))?;
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        1
    );

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error3")))?;
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    drop(tx);
    assert_stream_ended(&mut result, 500).await;

    Ok(())
}

#[tokio::test]
async fn test_on_error_handler_preserves_error_details_on_propagate() -> Result<()> {
    // Arrange Verify that propagated errors retain their original content
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.on_error(|err| {
        // Propagate errors containing "propagate"
        !err.to_string().contains("propagate")
    });

    // Act & Assert
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "should be consumed",
    )))?;
    assert_no_element_emitted(&mut result, 100).await;

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "propagate: important error details here",
    )))?;
    match unwrap_stream(&mut result, 100).await {
        StreamItem::Error(e) => {
            assert!(e.to_string().contains("propagate"));
            assert!(e.to_string().contains("important error details here"));
        }
        _ => panic!("Expected error"),
    }

    drop(tx);
    assert_stream_ended(&mut result, 500).await;

    Ok(())
}

#[tokio::test]
async fn test_on_error_handler_receives_correct_error_type() -> Result<()> {
    // Arrange
    let received_errors = Arc::new(Mutex::new(Vec::new()));
    let received_errors_clone = Arc::clone(&received_errors);

    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.on_error(move |err| {
        received_errors_clone.lock().push(err.to_string());
        true // Consume all
    });

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(1)))?;
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        1
    );

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "Stream processing failed",
    )))?;
    assert_no_element_emitted(&mut result, 100).await;

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "Another stream error",
    )))?;
    assert_no_element_emitted(&mut result, 100).await;

    tx.unbounded_send(StreamItem::Value(Sequenced::new(2)))?;
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        2
    );

    drop(tx);
    assert_stream_ended(&mut result, 500).await;

    // Assert
    let errors = received_errors.lock();
    assert_eq!(errors.len(), 2);
    assert!(errors[0].contains("Stream processing failed"));
    assert!(errors[1].contains("Another stream error"));

    Ok(())
}

#[tokio::test]
async fn test_on_error_handler_tracks_error_history() -> Result<()> {
    // Arrange Handler that tracks history and makes decisions based on patterns
    let history = Arc::new(Mutex::new(Vec::<String>::new()));
    let history_clone = Arc::clone(&history);

    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.on_error(move |err| {
        let msg = err.to_string();
        let mut hist = history_clone.lock();
        hist.push(msg.clone());

        // If we've seen 3+ errors, start propagating
        hist.len() < 3
    });

    // Act & Assert
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error1")))?;
    assert_no_element_emitted(&mut result, 100).await;

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error2")))?;
    assert_no_element_emitted(&mut result, 100).await;

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error3")))?;
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Fourth error - also propagated
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error4")))?;
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    drop(tx);
    assert_stream_ended(&mut result, 500).await;

    let hist = history.lock();
    assert_eq!(hist.len(), 4);

    Ok(())
}

#[tokio::test]
async fn test_on_error_handler_with_counter_state() -> Result<()> {
    // Arrange Handler that counts errors and only consumes the first 2
    let error_count = Arc::new(AtomicUsize::new(0));
    let error_count_clone = Arc::clone(&error_count);

    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.on_error(move |_err| {
        let count = error_count_clone.fetch_add(1, Ordering::SeqCst);
        count < 2 // Consume first 2 errors, propagate rest
    });

    // Act & Assert
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error1")))?;
    assert_no_element_emitted(&mut result, 100).await;

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error2")))?;
    assert_no_element_emitted(&mut result, 100).await;

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error3")))?;
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Fourth error - also propagated
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error4")))?;
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    tx.unbounded_send(StreamItem::Value(Sequenced::new(42)))?;
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        42
    );

    drop(tx);
    assert_stream_ended(&mut result, 500).await;

    assert_eq!(error_count.load(Ordering::SeqCst), 4);

    Ok(())
}

#[tokio::test]
async fn test_on_error_handler_with_external_flag() -> Result<()> {
    // Arrange Handler behavior controlled by external flag
    let should_consume = Arc::new(AtomicUsize::new(1)); // 1 = consume, 0 = propagate
    let should_consume_clone = Arc::clone(&should_consume);

    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.on_error(move |_| should_consume_clone.load(Ordering::SeqCst) == 1);

    // Act & Assert
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error1")))?;
    assert_no_element_emitted(&mut result, 100).await;

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error2")))?;
    assert_no_element_emitted(&mut result, 100).await;

    should_consume.store(0, Ordering::SeqCst);

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error3")))?;
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error4")))?;
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    should_consume.store(1, Ordering::SeqCst);

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error5")))?;
    assert_no_element_emitted(&mut result, 100).await;

    drop(tx);
    assert_stream_ended(&mut result, 500).await;

    Ok(())
}

#[tokio::test]
async fn test_on_error_handler_with_rate_limiting_behavior() -> Result<()> {
    // Arrange Handler that consumes up to N errors per "window" (simulated)
    // In this test, we consume up to 2 consecutive errors, then propagate until a value comes
    let consecutive_errors = Arc::new(AtomicUsize::new(0));
    let consecutive_errors_clone = Arc::clone(&consecutive_errors);

    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();

    // We need to track values separately to reset counter
    // For simplicity, we'll just use the counter behavior
    let mut result = stream.on_error(move |_err| {
        let count = consecutive_errors_clone.fetch_add(1, Ordering::SeqCst);
        count < 2 // Allow first 2 consecutive errors
    });

    // Act & Assert
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error1")))?;
    assert_no_element_emitted(&mut result, 100).await;

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error2")))?;
    assert_no_element_emitted(&mut result, 100).await;

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error3")))?;
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    tx.unbounded_send(StreamItem::Value(Sequenced::new(42)))?;
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        42
    );

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error4")))?;
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    drop(tx);
    assert_stream_ended(&mut result, 500).await;

    Ok(())
}

#[tokio::test]
async fn test_on_error_handles_errors_from_combine_latest() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel_with_errors::<Sequenced<i32>>();
    let (tx2, stream2) = test_channel_with_errors::<Sequenced<i32>>();

    let handled_errors = Arc::new(Mutex::new(Vec::new()));
    let handled_errors_clone = handled_errors.clone();

    let mut result = stream1
        .combine_latest(vec![stream2], |_| true)
        .on_error(move |err| {
            handled_errors_clone.lock().push(err.to_string());
            true // Consume all errors
        });

    // Act & Assert
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 1)))?;
    tx2.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(20, 2)))?;
    let val = unwrap_value(Some(unwrap_stream(&mut result, 500).await));
    assert_eq!(val.values(), &[10, 20]);

    tx1.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "combine error 1",
    )))?;
    assert_no_element_emitted(&mut result, 100).await;

    // Verify error was handled
    assert_eq!(handled_errors.lock().len(), 1);

    // Continue after error - stream still works
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(30, 3)))?;
    let val = unwrap_value(Some(unwrap_stream(&mut result, 500).await));
    assert_eq!(val.values(), &[30, 20]);

    Ok(())
}

#[tokio::test]
async fn test_on_error_handles_errors_from_ordered_merge() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel_with_errors::<Sequenced<TestData>>();
    let (tx2, stream2) = test_channel_with_errors::<Sequenced<TestData>>();

    let handled_errors = Arc::new(Mutex::new(Vec::new()));
    let handled_errors_clone = handled_errors.clone();

    let mut result = stream1.ordered_merge(vec![stream2]).on_error(move |err| {
        handled_errors_clone.lock().push(err.to_string());
        true // Consume all errors
    });

    // Act & Assert
    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        person_alice(),
        1,
    )))?;
    let val = unwrap_value(Some(unwrap_stream(&mut result, 500).await));
    assert_eq!(val.value(), &person_alice());

    tx2.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        person_bob(),
        2,
    )))?;
    let val = unwrap_value(Some(unwrap_stream(&mut result, 500).await));
    assert_eq!(val.value(), &person_bob());

    tx1.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "stream1 error",
    )))?;
    assert_no_element_emitted(&mut result, 100).await;

    tx2.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "stream2 error",
    )))?;
    assert_no_element_emitted(&mut result, 100).await;

    {
        let errors = handled_errors.lock();
        assert_eq!(errors.len(), 2);
        assert!(errors[0].contains("stream1 error"));
        assert!(errors[1].contains("stream2 error"));
    }

    tx1.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        person_charlie(),
        3,
    )))?;
    let val = unwrap_value(Some(unwrap_stream(&mut result, 500).await));
    assert_eq!(val.value(), &person_charlie());

    Ok(())
}

#[tokio::test]
async fn test_on_error_handles_errors_from_take_latest_when() -> Result<()> {
    // Arrange
    let (source_tx, source_stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let (trigger_tx, trigger_stream) = test_channel_with_errors::<Sequenced<TestData>>();

    let source_errors = Arc::new(Mutex::new(0));
    let trigger_errors = Arc::new(Mutex::new(0));
    let source_errors_clone = source_errors.clone();
    let trigger_errors_clone = trigger_errors.clone();

    let mut result = source_stream
        .take_latest_when(
            trigger_stream,
            |t| matches!(t, TestData::Animal(a) if a.legs > 2),
        )
        .on_error(move |err| {
            let msg = err.to_string();
            if msg.contains("source") {
                *source_errors_clone.lock() += 1;
            } else if msg.contains("trigger") {
                *trigger_errors_clone.lock() += 1;
            }
            true // Consume all errors
        });

    // Act & Assert
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        person_alice(),
        1,
    )))?;
    assert_no_element_emitted(&mut result, 100).await;

    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        animal_dog(),
        2,
    )))?;
    let val = unwrap_value(Some(unwrap_stream(&mut result, 500).await));
    assert!(matches!(val.value(), TestData::Person(p) if p.name == "Alice"));

    source_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "source error",
    )))?;
    assert_no_element_emitted(&mut result, 100).await;
    assert_eq!(*source_errors.lock(), 1);

    trigger_tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "trigger error",
    )))?;
    assert_no_element_emitted(&mut result, 100).await;
    assert_eq!(*trigger_errors.lock(), 1);

    // 5. Continue after errors
    // 5. Continue after errors
    source_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        person_bob(),
        3,
    )))?;
    trigger_tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(
        animal_cat(),
        4,
    )))?;
    let val = unwrap_value(Some(unwrap_stream(&mut result, 500).await));
    assert!(matches!(val.value(), TestData::Person(p) if p.name == "Bob"));

    Ok(())
}

#[tokio::test]
async fn test_on_error_handles_rapid_consecutive_errors_in_pipeline() -> Result<()> {
    // Arrange Test that rapid consecutive errors are all handled correctly
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();

    let errors_handled = Arc::new(Mutex::new(0));
    let errors_clone = errors_handled.clone();

    let mut result = stream
        .map_ordered(|x| Sequenced::with_timestamp(x.value() * 2, x.timestamp()))
        .on_error(move |_err| {
            *errors_clone.lock() += 1;
            true
        });

    // Act
    for _i in 0..5 {
        tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error")))?;
        assert_no_element_emitted(&mut result, 50).await;
    }

    // Assert
    assert_eq!(*errors_handled.lock(), 5);

    // Verify stream still works after rapid errors
    tx.unbounded_send(StreamItem::Value(Sequenced::new(5)))?;
    let val: Sequenced<i32> = unwrap_value(Some(unwrap_stream(&mut result, 500).await));
    assert_eq!(*val.value(), 10); // 5 * 2 from map_ordered

    Ok(())
}

#[tokio::test]
async fn test_on_error_in_middle_of_chain() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();
    let early_errors = Arc::new(Mutex::new(0));
    let late_errors = Arc::new(Mutex::new(0));
    let early_errors_clone = early_errors.clone();
    let late_errors_clone = late_errors.clone();

    let mut stream = stream
        .on_error(move |err| {
            // Handle specific errors early
            if err.to_string().contains("early") {
                *early_errors_clone.lock() += 1;
                true // Consume early errors
            } else {
                false // Propagate other errors
            }
        })
        .combine_with_previous()
        .map_ordered(|with_prev| with_prev.current().clone())
        .on_error(move |err| {
            // Handle remaining errors late
            if err.to_string().contains("late") {
                *late_errors_clone.lock() += 1;
                true // Consume late errors
            } else {
                false // Propagate unhandled errors
            }
        });

    // Act & Assert
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_alice())))?;
    let val = unwrap_value(Some(unwrap_stream(&mut stream, 500).await));
    assert_eq!(val.value(), &person_alice());

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "early error 1",
    )))?;
    assert_no_element_emitted(&mut stream, 100).await;
    assert_eq!(*early_errors.lock(), 1);
    assert_eq!(*late_errors.lock(), 0);

    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_bob())))?;
    let val = unwrap_value(Some(unwrap_stream(&mut stream, 500).await));
    assert_eq!(val.value(), &person_bob());

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "late error 1",
    )))?;
    assert_no_element_emitted(&mut stream, 100).await;
    assert_eq!(*early_errors.lock(), 1);
    assert_eq!(*late_errors.lock(), 1);

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "early error 2",
    )))?;
    assert_no_element_emitted(&mut stream, 100).await;
    assert_eq!(*early_errors.lock(), 2);
    assert_eq!(*late_errors.lock(), 1);

    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_charlie())))?;
    let val = unwrap_value(Some(unwrap_stream(&mut stream, 500).await));
    assert_eq!(val.value(), &person_charlie());

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "late error 2",
    )))?;
    assert_no_element_emitted(&mut stream, 100).await;
    assert_eq!(
        *early_errors.lock(),
        2,
        "Should have handled 2 early errors"
    );
    assert_eq!(*late_errors.lock(), 2, "Should have handled 2 late errors");

    Ok(())
}

#[tokio::test]
async fn test_on_error_multiple_consecutive_errors() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.on_error(|err| err.to_string().contains("user"));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("user error1")))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("user error2")))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "network error3",
    )))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("user error4")))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(99)))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        99
    );

    // Act
    drop(tx);

    // Assert
    assert_stream_ended(&mut result, 500).await;

    Ok(())
}

#[tokio::test]
async fn test_on_error_multiple_errors_same_message() -> Result<()> {
    // Arrange Multiple errors with identical messages
    let seen_messages = Arc::new(Mutex::new(Vec::<String>::new()));
    let seen_messages_clone = Arc::clone(&seen_messages);

    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.on_error(move |err| {
        let msg = err.to_string();
        let mut seen = seen_messages_clone.lock();
        // Consume first occurrence of each message, propagate duplicates
        if seen.contains(&msg) {
            false
        } else {
            seen.push(msg);
            true
        }
    });

    // Act & Assert
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "connection lost",
    )))?;
    assert_no_element_emitted(&mut result, 100).await;

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("timeout")))?;
    assert_no_element_emitted(&mut result, 100).await;

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "connection lost",
    )))?;
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("parse error")))?;
    assert_no_element_emitted(&mut result, 100).await;

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("timeout")))?;
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    drop(tx);
    assert_stream_ended(&mut result, 500).await;

    let seen = seen_messages.lock();
    assert_eq!(seen.len(), 3);
    assert!(seen.contains(&"Stream processing error: connection lost".to_string()));
    assert!(seen.contains(&"Stream processing error: timeout".to_string()));
    assert!(seen.contains(&"Stream processing error: parse error".to_string()));

    Ok(())
}

#[tokio::test]
async fn test_on_error_only_errors_stream() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.on_error(|_| true);

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error1")))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error2")))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error3")))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    drop(tx);

    // Assert
    assert_stream_ended(&mut result, 500).await;

    Ok(())
}

#[tokio::test]
async fn test_on_error_partial_chain() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream
        .on_error(|err| err.to_string().contains("validation"))
        .on_error(|err| err.to_string().contains("mutex"));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "validation failed",
    )))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "network error",
    )))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "mutex poisoned",
    )))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(42)))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        42
    );

    // Act
    drop(tx);

    // Assert
    assert_stream_ended(&mut result, 500).await;

    Ok(())
}

#[tokio::test]
async fn test_on_error_preserves_value_order() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.on_error(|_| true);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 1)))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        1
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error")))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(2, 2)))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        2
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error")))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(3, 3)))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        3
    );

    // Act
    drop(tx);

    // Assert
    assert_stream_ended(&mut result, 500).await;

    Ok(())
}

#[tokio::test]
async fn test_on_error_propagates_all_errors() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.on_error(|_err| false);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(1)))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        1
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error1")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(2)))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        2
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error2")))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    Ok(())
}

#[tokio::test]
async fn test_on_error_propagation_stops_at_first_handler() -> Result<()> {
    // Arrange Multiple on_error handlers - error stops at first matching handler
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();

    let handler1_count = Arc::new(Mutex::new(0));
    let handler2_count = Arc::new(Mutex::new(0));
    let handler3_count = Arc::new(Mutex::new(0));
    let h1 = handler1_count.clone();
    let h2 = handler2_count.clone();
    let h3 = handler3_count.clone();

    let mut result = stream
        .on_error(move |err| {
            *h1.lock() += 1;
            // Only handle errors containing "type1"
            err.to_string().contains("type1")
        })
        .map_ordered(|x| x)
        .on_error(move |err| {
            *h2.lock() += 1;
            // Only handle errors containing "type2"
            err.to_string().contains("type2")
        })
        .filter_ordered(|_| true)
        .on_error(move |_err| {
            *h3.lock() += 1;
            // Catch-all handler
            true
        });

    // Act & Assert
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("type1 error")))?;
    assert_no_element_emitted(&mut result, 100).await;
    assert_eq!(*handler1_count.lock(), 1);
    assert_eq!(*handler2_count.lock(), 0);
    assert_eq!(*handler3_count.lock(), 0);

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("type2 error")))?;
    assert_no_element_emitted(&mut result, 100).await;
    assert_eq!(*handler1_count.lock(), 2); // Saw it but didn't handle
    assert_eq!(*handler2_count.lock(), 1); // Handled it
    assert_eq!(*handler3_count.lock(), 0);

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("type3 error")))?;
    assert_no_element_emitted(&mut result, 100).await;
    assert_eq!(*handler1_count.lock(), 3); // Saw it
    assert_eq!(*handler2_count.lock(), 2); // Saw it
    assert_eq!(*handler3_count.lock(), 1); // Handled it

    tx.unbounded_send(StreamItem::Value(Sequenced::new(42)))?;
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 500).await)).value(),
        42
    );

    Ok(())
}

#[tokio::test]
async fn test_on_error_rapid_error_sequence() -> Result<()> {
    // Arrange Many errors in rapid succession
    let error_count = Arc::new(AtomicUsize::new(0));
    let error_count_clone = Arc::clone(&error_count);

    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.on_error(move |_| {
        error_count_clone.fetch_add(1, Ordering::SeqCst);
        true // Consume all
    });

    // Act: Send 100 errors
    for i in 0..100 {
        tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(format!(
            "error{}",
            i
        ))))?;
    }

    tx.unbounded_send(StreamItem::Value(Sequenced::new(42)))?;
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        42
    );

    drop(tx);
    assert_stream_ended(&mut result, 500).await;

    // Assert
    assert_eq!(error_count.load(Ordering::SeqCst), 100);

    Ok(())
}

#[tokio::test]
async fn test_on_error_selective_by_message_content() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.on_error(|err| err.to_string().contains("user"));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(1)))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        1
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("user error")))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "network error",
    )))?;

    // Assert
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(_)
    ));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(2)))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        2
    );

    Ok(())
}

#[tokio::test]
async fn test_on_error_selective_handling_in_composed_pipeline() -> Result<()> {
    // Arrange Complex pipeline with selective error handling
    // source -> map_ordered -> on_error(handles "transient") -> filter_ordered -> on_error(handles "validation")
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();

    let transient_errors = Arc::new(Mutex::new(0));
    let validation_errors = Arc::new(Mutex::new(0));
    let transient_clone = transient_errors.clone();
    let validation_clone = validation_errors.clone();

    let mut result = stream
        .map_ordered(|x| {
            // Add " mapped" suffix to person names
            if let TestData::Person(p) = x.value() {
                Sequenced::with_timestamp(
                    TestData::Person(fluxion_test_utils::person::Person {
                        name: format!("{} mapped", p.name),
                        age: p.age,
                    }),
                    x.timestamp(),
                )
            } else {
                x.clone()
            }
        })
        .on_error(move |err| {
            // Handle transient errors after map
            if err.to_string().contains("transient") {
                *transient_clone.lock() += 1;
                true
            } else {
                false
            }
        })
        .filter_ordered(|t| {
            // Only pass through Person types
            matches!(t, TestData::Person(_))
        })
        .on_error(move |err| {
            // Handle validation errors after filter
            if err.to_string().contains("validation") {
                *validation_clone.lock() += 1;
                true
            } else {
                false // Propagate other errors
            }
        });

    // Act & Assert
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_alice())))?;
    let val = unwrap_value(Some(unwrap_stream(&mut result, 500).await));
    assert!(matches!(val.value(), TestData::Person(p) if p.name == "Alice mapped"));

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "transient network issue",
    )))?;
    assert_no_element_emitted(&mut result, 100).await;
    assert_eq!(*transient_errors.lock(), 1);
    assert_eq!(*validation_errors.lock(), 0);

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "validation failed",
    )))?;
    assert_no_element_emitted(&mut result, 100).await;
    assert_eq!(*transient_errors.lock(), 1);
    assert_eq!(*validation_errors.lock(), 1);

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "critical system failure",
    )))?;
    // This error should propagate to the output
    assert!(matches!(
        unwrap_stream(&mut result, 100).await,
        StreamItem::Error(e) if e.to_string().contains("critical")
    ));

    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_bob())))?;
    let val = unwrap_value(Some(unwrap_stream(&mut result, 500).await));
    assert!(matches!(val.value(), TestData::Person(p) if p.name == "Bob mapped"));

    Ok(())
}

#[tokio::test]
async fn test_on_error_three_level_chain() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream
        .on_error(|err| err.to_string().contains("level1"))
        .on_error(|err| err.to_string().contains("level2"))
        .on_error(|_| true); // Catch-all

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "level1 error",
    )))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "level2 error",
    )))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("other error")))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(100)))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        100
    );

    // Act
    drop(tx);

    // Assert
    assert_stream_ended(&mut result, 500).await;

    Ok(())
}

#[tokio::test]
async fn test_on_error_with_combine_with_previous_maintains_previous_value() -> Result<()> {
    // Arrange combine_with_previous tracks previous value, on_error handles errors
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();

    let errors_handled = Arc::new(Mutex::new(0));
    let errors_clone = errors_handled.clone();

    let mut result = stream.combine_with_previous().on_error(move |_err| {
        *errors_clone.lock() += 1;
        true
    });

    // Act & Assert
    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_alice())))?;
    let val = unwrap_value(Some(unwrap_stream(&mut result, 500).await));
    assert!(val.previous().is_none());
    assert!(matches!(val.current().value(), TestData::Person(p) if p.name == "Alice"));

    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_bob())))?;
    let val = unwrap_value(Some(unwrap_stream(&mut result, 500).await));
    assert!(matches!(val.previous().unwrap().value(), TestData::Person(p) if p.name == "Alice"));
    assert!(matches!(val.current().value(), TestData::Person(p) if p.name == "Bob"));

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "combine error",
    )))?;
    assert_no_element_emitted(&mut result, 100).await;
    assert_eq!(*errors_handled.lock(), 1);

    tx.unbounded_send(StreamItem::Value(Sequenced::new(person_charlie())))?;
    let val = unwrap_value(Some(unwrap_stream(&mut result, 500).await));
    assert!(matches!(val.previous().unwrap().value(), TestData::Person(p) if p.name == "Bob"));
    assert!(matches!(val.current().value(), TestData::Person(p) if p.name == "Charlie"));

    Ok(())
}

#[tokio::test]
async fn test_on_error_with_scan_ordered_preserves_accumulator_state() -> Result<()> {
    // Arrange scan_ordered accumulates state, on_error handles errors without affecting state
    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();

    let errors_handled = Arc::new(Mutex::new(0));
    let errors_clone = errors_handled.clone();

    let mut result = stream
        .scan_ordered(0i32, |acc, value| {
            *acc += value;
            *acc
        })
        .on_error(move |_err| {
            *errors_clone.lock() += 1;
            true // Consume errors
        });

    // Act & Assert
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(10, 1)))?;
    let val: Sequenced<i32> = unwrap_value(Some(unwrap_stream(&mut result, 500).await));
    assert_eq!(*val.value(), 10);

    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(20, 2)))?;
    let val = unwrap_value(Some(unwrap_stream(&mut result, 500).await));
    assert_eq!(*val.value(), 30);

    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("scan error")))?;
    assert_no_element_emitted(&mut result, 100).await;
    assert_eq!(*errors_handled.lock(), 1);

    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(5, 3)))?;
    let val = unwrap_value(Some(unwrap_stream(&mut result, 500).await));
    assert_eq!(*val.value(), 35);

    // 5. Another error
    // 5. Another error
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error(
        "another error",
    )))?;
    assert_no_element_emitted(&mut result, 100).await;
    assert_eq!(*errors_handled.lock(), 2);

    // 6. Continue: 35 + 15 = 50
    // 6. Continue: 35 + 15 = 50
    tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(15, 4)))?;
    let val = unwrap_value(Some(unwrap_stream(&mut result, 500).await));
    assert_eq!(*val.value(), 50);

    Ok(())
}

#[tokio::test]
async fn test_on_error_with_side_effects() -> Result<()> {
    // Arrange
    let error_log = Arc::new(Mutex::new(Vec::new()));
    let error_log_clone = Arc::clone(&error_log);

    let (tx, stream) = test_channel_with_errors::<Sequenced<i32>>();
    let mut result = stream.on_error(move |err| {
        error_log_clone.lock().push(err.to_string());
        true // Consume after logging
    });

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(1)))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        1
    );

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error1")))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("error2")))?;

    // Assert
    assert_no_element_emitted(&mut result, 100).await;

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(2)))?;

    // Assert
    assert_eq!(
        *unwrap_value(Some(unwrap_stream(&mut result, 100).await)).value(),
        2
    );

    // Act
    drop(tx);

    // Assert
    assert_stream_ended(&mut result, 500).await;

    // Act
    let logs = error_log.lock();

    // Assert
    assert_eq!(logs.len(), 2);
    assert!(logs[0].contains("error1"));
    assert!(logs[1].contains("error2"));

    Ok(())
}

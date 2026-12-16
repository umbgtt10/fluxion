// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::runtime::impls::tokio::TokioTimer;
use fluxion_rx::runtime::timer::Timer;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::time::throttle::throttle_ext::ThrottleExt;
use fluxion_rx::time::tokio_timestamped::TokioTimestamped;
use fluxion_test_utils::helpers::test_channel_with_errors;
use fluxion_test_utils::test_data::TestData;
use fluxion_test_utils::{helpers::recv_timeout, person::Person, test_data::person_alice};
use futures::channel::mpsc::unbounded;
use futures::StreamExt;
use std::time::Duration;
use tokio::spawn;
use tokio::time::pause;

#[tokio::test]
async fn test_throttle_chained_with_map_error_propagation() -> Result<()> {
    // Arrange
    let timer = TokioTimer;
    pause();

    let (tx, stream) = test_channel_with_errors::<TokioTimestamped<TestData>>();

    let throttled = stream
        .map_ordered(|x| {
            let val = if let TestData::Person(p) = x.value {
                TestData::Person(Person::new(p.name, p.age * 2))
            } else {
                x.value
            };
            TokioTimestamped::new(val, x.timestamp)
        })
        .throttle(Duration::from_millis(100));

    let (result_tx, mut result_rx) = unbounded();

    spawn(async move {
        let mut stream = throttled;
        while let Some(item) = stream.next().await {
            result_tx.unbounded_send(item).unwrap();
        }
    });

    // Act
    let error = FluxionError::stream_error("test error");
    tx.unbounded_send(StreamItem::Error(error.clone()))?;

    // Assert
    assert_eq!(
        recv_timeout(&mut result_rx, 1000)
            .await
            .unwrap()
            .err()
            .expect("Expected Error")
            .to_string(),
        error.to_string()
    );

    // Act
    tx.unbounded_send(StreamItem::Value(TokioTimestamped::new(
        person_alice(),
        timer.now(),
    )))?;

    // Assert
    assert_eq!(
        recv_timeout(&mut result_rx, 1000)
            .await
            .unwrap()
            .ok()
            .expect("Expected Value")
            .value,
        TestData::Person(Person::new("Alice".to_string(), 50))
    );

    Ok(())
}

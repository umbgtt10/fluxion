// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use fluxion_core::stream_item::StreamItem;
use fluxion_rx::runtime::impls::tokio::tokio_runtime::TokioRuntime;
use fluxion_rx::time::timeout::timeout_stream::TimeoutStream;
use fluxion_rx::time::tokio_timestamped::TokioTimestamped;
use fluxion_test_utils::helpers::test_channel;
use fluxion_test_utils::test_data::TestData;
use fluxion_test_utils::test_stream_ext::TestStreamExt;
use futures::{StreamExt, poll};
use std::time::Duration;
use tokio::time::{advance, pause};

#[tokio::test]
async fn poll_next_without_a_value_in_time_emits_a_timeout_error() {
    // Arrange
    pause();
    let (_tx, stream) = test_channel::<TokioTimestamped<TestData>>();
    let mut timed = Box::pin(TimeoutStream::<_, _, TokioRuntime>::new(
        stream,
        Duration::from_millis(100),
    ));
    let first_poll = poll!(timed.next());

    // Act
    advance(Duration::from_millis(100)).await;

    // Assert
    assert!(first_poll.is_pending());
    assert!(matches!(timed.unwrap_next(100).await, StreamItem::Error(_)));
}

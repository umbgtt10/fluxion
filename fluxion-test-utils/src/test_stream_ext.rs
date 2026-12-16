// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use core::fmt::Debug;
use core::future::Future;
use fluxion_core::stream_item::StreamItem;
use futures::stream::StreamExt;
use futures::Stream;
use std::time::Duration;
use tokio::select;
use tokio::time::sleep;

/// A stream's assertions for tests, each bounded by a timeout, so a stream that stalls fails its test instead of
/// hanging it.
///
/// # Example
///
/// ```rust
/// use fluxion_test_utils::helpers::test_channel;
/// use fluxion_test_utils::sequenced::Sequenced;
/// use fluxion_test_utils::test_data::TestData;
/// use fluxion_test_utils::test_stream_ext::TestStreamExt;
///
/// # async fn example() {
/// let (tx, mut stream) = test_channel();
/// tx.unbounded_send(Sequenced::new(TestData::person_alice())).unwrap();
///
/// // Waits up to 500ms for the item to arrive
/// let item = stream.unwrap_next(500).await;
/// # }
/// ```
pub trait TestStreamExt: Stream + Unpin {
    /// Asserts that the stream ends within the timeout.
    ///
    /// # Panics
    ///
    /// Panics if the stream yields an item, or does not end within the timeout.
    ///
    /// # Example
    ///
    /// ```rust
    /// use fluxion_test_utils::helpers::test_channel;
    /// use fluxion_test_utils::test_stream_ext::TestStreamExt;
    ///
    /// # async fn example() {
    /// let (tx, mut stream) = test_channel::<i32>();
    /// drop(tx); // Close the stream
    ///
    /// // This will pass because the stream has ended
    /// stream.assert_ended(500).await;
    /// # }
    /// ```
    fn assert_ended(&mut self, timeout_ms: u64) -> impl Future<Output = ()>;

    /// Asserts that the stream yields nothing within the timeout.
    ///
    /// # Panics
    ///
    /// Panics if the stream yields an item or ends within the timeout.
    fn assert_no_element_emitted(&mut self, timeout_ms: u64) -> impl Future<Output = ()>
    where
        Self::Item: Debug;

    /// Collects the values the stream yields until it ends or stays silent for the timeout, skipping its errors.
    ///
    /// # Example
    ///
    /// ```rust
    /// use fluxion_test_utils::helpers::test_channel;
    /// use fluxion_test_utils::sequenced::Sequenced;
    /// use fluxion_test_utils::test_data::TestData;
    /// use fluxion_test_utils::test_stream_ext::TestStreamExt;
    ///
    /// # async fn example() {
    /// let (tx, mut stream) = test_channel();
    /// tx.unbounded_send(Sequenced::new(TestData::person_alice())).unwrap();
    /// tx.unbounded_send(Sequenced::new(TestData::person_bob())).unwrap();
    /// drop(tx);
    ///
    /// let results = stream.unwrap_all(100).await;
    /// assert_eq!(results.len(), 2);
    /// # }
    /// ```
    fn unwrap_all<T>(&mut self, timeout_ms: u64) -> impl Future<Output = Vec<T>>
    where
        Self: Stream<Item = StreamItem<T>>;

    /// The stream's next item, waiting up to the timeout for spawned tasks to deliver it.
    ///
    /// # Panics
    ///
    /// Panics if the stream ends, or no item arrives within the timeout.
    fn unwrap_next(&mut self, timeout_ms: u64) -> impl Future<Output = Self::Item>;
}

impl<S> TestStreamExt for S
where
    S: Stream + Unpin,
{
    async fn assert_ended(&mut self, timeout_ms: u64) {
        select! {
            item = self.next() => {
                if item.is_some() { panic!("Expected stream to end but it returned a value") }
            }
            () = sleep(Duration::from_millis(timeout_ms)) => {
                panic!("Timeout: Stream did not end within {} ms", timeout_ms)
            }
        }
    }

    async fn assert_no_element_emitted(&mut self, timeout_ms: u64)
    where
        Self::Item: Debug,
    {
        select! {
            state = self.next() => {
                panic!("Unexpected element emitted {:?}, expected no output.", state);
            }
            () = sleep(Duration::from_millis(timeout_ms)) => {
            }
        }
    }

    async fn unwrap_all<T>(&mut self, timeout_ms: u64) -> Vec<T>
    where
        Self: Stream<Item = StreamItem<T>>,
    {
        let mut results = Vec::new();
        loop {
            let item = select! {
                item = self.next() => item,
                () = sleep(Duration::from_millis(timeout_ms)) => break,
            };

            match item {
                Some(StreamItem::Value(val)) => results.push(val),
                Some(StreamItem::Error(_)) => continue,
                None => break,
            }
        }
        results
    }

    async fn unwrap_next(&mut self, timeout_ms: u64) -> Self::Item {
        select! {
            item = self.next() => {
                item.unwrap()
            }
            () = sleep(Duration::from_millis(timeout_ms)) => {
                panic!("Timeout: No item received within {} ms", timeout_ms)
            }
        }
    }
}

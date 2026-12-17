// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use core::fmt::Debug;
use fastrand::Rng;
use fluxion_core::fluxion::Fluxion;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use futures::future::ready;
use futures::{Stream, StreamExt};

/// The [`sample_ratio`](SampleRatioExt::sample_ratio) operator, on every stream of
/// [`StreamItem`]s.
pub trait SampleRatioExt<T>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    /// Emits each value with the probability `ratio`, and every error.
    ///
    /// Each value draws a number in `[0, 1)` from a `fastrand` generator seeded with `seed`, and
    /// is emitted if the number is below `ratio`: `1.0` keeps every value, `0.0` none. Errors draw
    /// no number, so the same seed and the same values give the same selection. Nothing is
    /// buffered or reordered, and the stream ends when the source ends.
    ///
    /// # Panics
    ///
    /// At the call, when `ratio` is not within `0.0..=1.0`, NaN included:
    ///
    /// ```should_panic
    /// use fluxion_rx::stream::sample_ratio::sample_ratio_ext::SampleRatioExt;
    /// use fluxion_test_utils::helpers::test_channel;
    /// use fluxion_test_utils::sequenced::Sequenced;
    ///
    /// let (_tx, source) = test_channel::<Sequenced<i32>>();
    /// let _sampled = source.sample_ratio(1.5, 42);
    /// ```
    ///
    /// # Errors
    ///
    /// An `Error` item is always passed on, whatever the ratio, and the stream continues.
    ///
    /// # Timestamps
    ///
    /// A value keeps its own timestamp: the item emitted is the source's item.
    ///
    /// # Runtimes
    ///
    /// Every runtime.
    ///
    /// # Example
    ///
    /// ```
    /// use fluxion_core::fluxion_error::FluxionError;
    /// use fluxion_core::stream_item::StreamItem;
    /// use fluxion_rx::stream::sample_ratio::sample_ratio_ext::SampleRatioExt;
    /// use fluxion_test_utils::helpers::test_channel_with_errors;
    /// use fluxion_test_utils::sequenced::Sequenced;
    /// use futures::StreamExt;
    ///
    /// # use anyhow::Result;
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() -> Result<()> {
    /// let mut runs = Vec::new();
    /// for _ in 0..2 {
    ///     let (tx, source) = test_channel_with_errors::<Sequenced<u64>>();
    ///     for n in 0..20 {
    ///         tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(n, n)))?;
    ///     }
    ///     drop(tx);
    ///     runs.push(source.sample_ratio(0.5, 42).collect::<Vec<_>>().await);
    /// }
    /// assert_eq!(runs[0], runs[1]);
    /// assert!(!runs[0].is_empty() && runs[0].len() < 20);
    ///
    /// let (tx, source) = test_channel_with_errors::<Sequenced<u64>>();
    /// tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 1)))?;
    /// tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("dropped frame")))?;
    /// drop(tx);
    /// let items: Vec<_> = source.sample_ratio(0.0, 42).collect().await;
    /// assert_eq!(items.len(), 1);
    /// assert!(items[0].is_error());
    /// # Ok(())
    /// # }
    /// ```
    fn sample_ratio(
        self,
        ratio: f64,
        seed: u64,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync
    where
        Self: Unpin + MaybeSend + MaybeSync + 'static;
}

impl<S, T> SampleRatioExt<T> for S
where
    S: Stream<Item = StreamItem<T>>,
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    fn sample_ratio(
        self,
        ratio: f64,
        seed: u64,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync
    where
        Self: Unpin + MaybeSend + MaybeSync + 'static,
    {
        assert!(
            (0.0..=1.0).contains(&ratio),
            "sample_ratio: ratio must be between 0.0 and 1.0, got {ratio}"
        );

        let mut rng = Rng::with_seed(seed);

        self.filter_map(move |item| {
            ready(match item {
                StreamItem::Value(value) => {
                    if rng.f64() < ratio {
                        Some(StreamItem::Value(value))
                    } else {
                        None
                    }
                }
                StreamItem::Error(e) => Some(StreamItem::Error(e)),
            })
        })
    }
}

// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::stream::partition::partitioned_stream::PartitionedStream;
use core::fmt::Debug;
use fluxion_core::fluxion::Fluxion;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_sync::MaybeSync;

/// The two streams [`partition`](crate::stream::partition::partition_ext::PartitionExt::partition)
/// returns.
///
/// Each can be consumed or dropped on its own: dropping one discards the values routed to it,
/// and the other goes on.
///
/// # Example
///
/// ```
/// use fluxion_core::stream_item::StreamItem;
/// use fluxion_rx::stream::partition::partition_ext::PartitionExt;
/// use fluxion_rx::stream::partition::partitioned::Partitioned;
/// use fluxion_test_utils::helpers::test_channel;
/// use fluxion_test_utils::sequenced::Sequenced;
/// use futures::StreamExt;
///
/// # use anyhow::Result;
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() -> Result<()> {
/// let (tx, source) = test_channel::<Sequenced<i32>>();
/// let Partitioned { matching, non_matching } = source.partition(|n: &i32| *n >= 10);
/// drop(non_matching);
///
/// for (n, timestamp) in [(5, 1), (12, 2), (7, 3), (30, 4)] {
///     tx.unbounded_send(Sequenced::with_timestamp(n, timestamp))?;
/// }
/// drop(tx);
///
/// let large: Vec<_> = matching.collect().await;
/// assert_eq!(
///     large,
///     vec![
///         StreamItem::Value(Sequenced::with_timestamp(12, 2)),
///         StreamItem::Value(Sequenced::with_timestamp(30, 4)),
///     ]
/// );
/// # Ok(())
/// # }
/// ```
pub struct Partitioned<T: Fluxion>
where
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    /// The values the predicate accepted, and the first error.
    pub matching: PartitionedStream<T>,
    /// The values the predicate rejected, and the first error.
    pub non_matching: PartitionedStream<T>,
}

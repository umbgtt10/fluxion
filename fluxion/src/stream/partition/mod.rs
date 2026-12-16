// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

//! Partition operator that splits a stream into two based on a predicate.
//!
//! The [`partition`](crate::stream::partition::partition_ext::PartitionExt::partition) operator routes each item to one of two
//! output streams based on a predicate function, returned as a
//! [`Partitioned`](crate::stream::partition::partitioned::Partitioned): items satisfying the
//! predicate go to its `matching` stream, the others to its `non_matching` stream.
//!
//! # Runtime Requirements
//!
//! This operator requires one of the following runtime features:
//! - `runtime-tokio` (default)
//! - `runtime-smol`
//! - `runtime-async-std`
//! - Or compiling for `wasm32` target
//!
//! It is not available when compiling without a runtime (no_std + alloc only).
//!
//! ## Characteristics
//!
//! - **Chain-breaking**: Returns two streams in a record, cannot chain further on the original
//! - **Spawns task**: Routing runs in a background Tokio task
//! - **Timestamp-preserving**: Original timestamps are preserved in both output streams
//! - **Routing**: Every item goes to exactly one output stream
//! - **Non-blocking**: Both streams can be consumed independently
//! - **Hot**: Uses internal subjects for broadcasting (late consumers miss items)
//! - **Error propagation**: Errors are sent to both output streams
//! - **Unbounded buffers**: Items are buffered in memory until consumed
//!
//! ## Buffer Behavior
//!
//! The partition operator uses unbounded internal channels. If one partition stream
//! is consumed slowly (or not at all), items destined for that stream will accumulate
//! in memory. This is typically fine for balanced workloads, but be aware:
//!
//! - If you only consume one partition, items for the other still buffer
//! - For high-throughput streams with imbalanced consumption, consider adding
//!   backpressure mechanisms downstream
//! - Dropping one partition stream is safe; items for it are simply discarded
//!
//! ## Example
//!
//! ```rust
//! use fluxion_rx::stream::into_fluxion_stream::into_fluxion_stream::IntoFluxionStream;
//! use fluxion_rx::stream::partition::partition_ext::PartitionExt;
//! use fluxion_rx::stream::partition::partitioned::Partitioned;
//! use fluxion_test_utils::sequenced::Sequenced;
//! use futures::StreamExt;
//!
//! # async fn example() {
//! let (tx, rx) = async_channel::unbounded();
//!
//! // Partition numbers into even and odd
//! let Partitioned { matching: mut evens, non_matching: mut odds } = rx.into_fluxion_stream()
//!     .partition(|n: &i32| n % 2 == 0);
//!
//! tx.try_send(Sequenced::new(1)).unwrap();
//! tx.try_send(Sequenced::new(2)).unwrap();
//! tx.try_send(Sequenced::new(3)).unwrap();
//! tx.try_send(Sequenced::new(4)).unwrap();
//! drop(tx);
//!
//! // Evens: 2, 4
//! assert_eq!(evens.next().await.unwrap().unwrap().into_inner(), 2);
//! assert_eq!(evens.next().await.unwrap().unwrap().into_inner(), 4);
//!
//! // Odds: 1, 3
//! assert_eq!(odds.next().await.unwrap().unwrap().into_inner(), 1);
//! assert_eq!(odds.next().await.unwrap().unwrap().into_inner(), 3);
//! # }
//! ```
//!
//! ## Use Cases
//!
//! - **Error routing**: Separate successful values from validation failures
//! - **Priority queues**: Split high-priority and low-priority items
//! - **Type routing**: Route different enum variants to specialized handlers
//! - **Threshold filtering**: Split values above/below a threshold

pub mod partition_ext;
pub mod partitioned;
pub mod partitioned_stream;

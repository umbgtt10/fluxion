// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

//! Reactive streams whose items carry their own timestamps, ordered by them wherever streams combine.
//!
//! Every item is a [`StreamItem`]: a value or a [`FluxionError`], which travels down the pipeline like a value.
//! Every operator is an extension trait on such a stream, listed in [`stream`], [`time`] and [`exec`]; each trait
//! method holds its operator's full reference. fluxion runs on tokio (the default), smol, async-std, WASM and
//! Embassy, picked by a cargo feature.
//!
//! ```rust
//! use fluxion_core::stream_item::StreamItem;
//! use fluxion_rx::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt;
//! use fluxion_rx::stream::into_fluxion_stream::into_fluxion_stream::IntoFluxionStream;
//! use fluxion_test_utils::sequenced::Sequenced;
//! use futures::StreamExt;
//!
//! # #[tokio::main(flavor = "current_thread")]
//! # async fn main() -> anyhow::Result<()> {
//! let (tx, rx) = async_channel::unbounded();
//! let even = rx.into_fluxion_stream().filter_ordered(|value: &i32| value % 2 == 0);
//!
//! for (value, timestamp) in [(1, 1), (2, 2), (4, 3)] {
//!     tx.try_send(Sequenced::with_timestamp(value, timestamp))?;
//! }
//! drop(tx);
//!
//! let items: Vec<_> = even.collect().await;
//! assert_eq!(
//!     items,
//!     vec![
//!         StreamItem::Value(Sequenced::with_timestamp(2, 2)),
//!         StreamItem::Value(Sequenced::with_timestamp(4, 3)),
//!     ]
//! );
//! # Ok(())
//! # }
//! ```
//!
//! An item's timestamp comes from [`Timestamped`], which the producer implements or wraps its type in:
//!
//! ```rust
//! use fluxion_core::timestamped::Timestamped;
//!
//! fn split<T: Timestamped>(item: T) -> (T::Timestamp, T::Inner) {
//!     (item.timestamp(), item.into_inner())
//! }
//! ```
//!
//! The guides in the repository's `docs/guides/` cover ordering, errors and runtimes across operators; its
//! `docs/ADRs/` record why fluxion is built as it is.
//!
//! [`StreamItem`]: fluxion_core::stream_item::StreamItem
//! [`FluxionError`]: fluxion_core::fluxion_error::FluxionError
//! [`Timestamped`]: fluxion_core::timestamped::Timestamped

#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]
#![allow(clippy::multiple_crate_versions, clippy::doc_markdown)]

extern crate alloc;

#[macro_use]
pub mod logging;

pub mod exec;
#[cfg(doctest)]
pub mod guides;
pub mod ordered_merge;
#[cfg(doctest)]
pub mod readme;
pub mod runtime;
pub mod stream;
pub mod time;

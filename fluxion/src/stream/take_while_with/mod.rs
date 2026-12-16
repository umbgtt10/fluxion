// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

//! Extension trait providing the `take_while_with` operator for timestamped streams.
//!
//! This operator conditionally emits elements from a source stream based on values
//! from a separate filter stream. The stream terminates when the filter condition
//! becomes false.
//!
//! # Behavior
//!
//! - Source values are emitted only when latest filter passes the predicate
//! - Filter stream updates change the gating condition
//! - Stream terminates immediately when filter predicate returns `false`
//! - Emitted values maintain their ordered wrapper
//!
//! # Example
//!
//! ```rust
//! use fluxion_rx::stream::take_while_with::take_while_ext::TakeWhileExt;
//! use fluxion_test_utils::{
//!     sequenced::Sequenced,
//!     helpers::{unwrap_value, test_channel},
//!     test_stream_ext::TestStreamExt
//! };
//!
//! # async fn example() {
//! // Create channels
//! let (tx_data, data_stream) = test_channel::<Sequenced<i32>>();
//! let (tx_gate, gate_stream) = test_channel::<Sequenced<bool>>();
//!
//! // Combine streams
//! let mut gated = data_stream.take_while_with(
//!     gate_stream,
//!     |gate_value| *gate_value == true
//! );
//!
//! // Send values
//! tx_gate.unbounded_send((true, 1).into()).unwrap();
//! tx_data.unbounded_send((1, 2).into()).unwrap();
//!
//! // Assert
//! assert_eq!(unwrap_value(Some(gated.unwrap_next(500).await)).value(), &1);
//! # }
//! ```
//!
//! # Use Cases
//!
//! - Emergency stop mechanism for data streams
//! - Time-bounded stream processing
//! - Conditional data forwarding with external control

pub mod take_while_ext;
pub mod take_while_item;

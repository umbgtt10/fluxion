// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

//! Stream operators with temporal ordering guarantees.
//!
//! This crate provides reactive stream combinators that maintain temporal ordering
//! across asynchronous operations. All operators work with types implementing the
//! [`Timestamped`](fluxion_core::timestamped::Timestamped) trait, which provides timestamp-based ordering for correct temporal sequencing.
//!
//! # Architecture
//!
//! The crate is built around several key concepts:
//!
//! - **Extension traits**: Each operator is provided via an extension trait for composability
//! - **[`Timestamped`](fluxion_core::timestamped::Timestamped) trait**: Types must have intrinsic timestamps for temporal ordering
//! - **Temporal correctness**: All operators respect the timestamp ordering of items across streams
//! - **One import per trait**: each operator's trait is imported from the file that defines it, e.g.
//!   `use fluxion_rx::stream::combine_latest::combine_latest_ext::CombineLatestExt;`
//!
//! ## Operator Categories
//!
//! ### Combination Operators
//!
//! - **[`combine_latest`](crate::stream::combine_latest::combine_latest_ext::CombineLatestExt::combine_latest)**: Emits when any stream emits, combining latest values from all streams
//! - **[`with_latest_from`](crate::stream::with_latest_from::with_latest_from_ext::WithLatestFromExt::with_latest_from)**: Samples secondary streams only when primary emits
//! - **[`ordered_merge`](crate::stream::ordered_merge::ordered_stream_ext::OrderedStreamExt::ordered_merge)**: Merges multiple streams preserving temporal order
//!
//! ### Filtering Operators
//!
//! - **[`emit_when`](crate::stream::emit_when::emit_when_ext::EmitWhenExt::emit_when)**: Gates source emissions based on filter stream conditions
//! - **[`take_latest_when`](crate::stream::take_latest_when::take_latest_when_ext::TakeLatestWhenExt::take_latest_when)**: Samples source when filter condition is met
//! - **[`take_while_with`](crate::stream::take_while_with::take_while_ext::TakeWhileExt::take_while_with)**: Emits while condition holds, terminates when false
//! - **[`filter_ordered`](crate::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt::filter_ordered)**: Filters items based on predicate
//! - **[`distinct_until_changed`](crate::stream::distinct_until_changed::distinct_until_changed_ext::DistinctUntilChangedExt::distinct_until_changed)**: Filters consecutive duplicates
//!
//! ### Transformation Operators
//!
//! - **[`scan_ordered`](crate::stream::scan_ordered::scan_ordered_ext::ScanOrderedExt::scan_ordered)**: Accumulates state across stream items, emitting intermediate results
//! - **[`combine_with_previous`](crate::stream::combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt::combine_with_previous)**: Pairs each value with previous value
//! - **[`map_ordered`](crate::stream::map_ordered::map_ordered_ext::MapOrderedExt::map_ordered)**: Transforms each item
//! - **[`start_with`](crate::stream::start_with::start_with_ext::StartWithExt::start_with)**: Prepends initial values
//!
//! # Temporal Ordering Explained
//!
//! All operators in this crate maintain **temporal ordering** - items are processed in the
//! order of their intrinsic ordering value, not the order they arrive at the operator.
//!
//! ## How It Works
//!
//! When multiple streams are combined:
//!
//! 1. Each stream item must implement [`Timestamped`](fluxion_core::timestamped::Timestamped), providing a comparable timestamp
//! 2. Operators use [`ordered_merge`](crate::stream::ordered_merge::ordered_stream_ext::OrderedStreamExt::ordered_merge) internally to sequence items
//! 3. Items are buffered and emitted in order of their timestamp
//! 4. Late-arriving items with earlier timestamps are placed correctly in the sequence
//!
//! ## Example: Out-of-Order Delivery
//!
//! ```
//! use fluxion_rx::stream::ordered_merge::ordered_stream_ext::OrderedStreamExt;
//! use fluxion_test_utils::{
//!     sequenced::Sequenced,
//!     helpers::test_channel,
//!     test_stream_ext::TestStreamExt
//! };
//!
//! # #[tokio::main]
//! # async fn main() {
//! let (tx1, stream1) = test_channel::<Sequenced<i32>>();
//! let (tx2, stream2) = test_channel::<Sequenced<i32>>();
//!
//! let mut merged = stream1.ordered_merge(vec![stream2]);
//!
//! // Send out of order - stream2 sends seq=1, stream1 sends seq=2
//! tx2.unbounded_send((100, 1).into()).unwrap();
//! tx1.unbounded_send((200, 2).into()).unwrap();
//!
//! // Items are emitted in temporal order (seq 1, then seq 2)
//! let first = merged.unwrap_next(500).await.unwrap();
//! assert_eq!(*first.value(), 100); // seq=1 arrives first despite being sent second
//! # }
//! ```
//!
//! # Operator Selection Guide
//!
//! Choose the right operator for your use case:
//!
//! ## When You Need Combined State
//!
//! | Operator | Use When | Triggers On | Example Use Case |
//! |----------|----------|-------------|------------------|
//! | [`combine_latest`] | You need latest from all streams | Any stream emits | Dashboard combining multiple data sources |
//! | [`with_latest_from`] | You have primary + context streams | Primary emits only | User clicks enriched with latest config |
//!
//! ## When You Need All Items
//!
//! | Operator | Use When | Output | Example Use Case |
//! |----------|----------|--------|------------------|
//! | [`ordered_merge`] | Merge multiple sources in order | Every item from all streams | Event log from multiple services |
//! | [`combine_with_previous`] | Compare consecutive items | Pairs of (previous, current) | Detecting value changes |
//!
//! ## When You Need Conditional Emission
//!
//! | Operator | Use When | Behavior | Example Use Case |
//! |----------|----------|----------|------------------|
//! | [`emit_when`] | Gate by condition | Emits source when filter is true | Send notifications only when enabled |
//! | [`take_latest_when`] | Sample on condition | Emits latest source when filter triggers | Sample sensor on button press |
//! | [`take_while_with`] | Stop on condition | Emits until condition false, then stops | Process until timeout |
//!
//! # Performance Characteristics
//!
//! ## Memory Usage
//!
//! - **[`combine_latest`]**: $O(n)$ - stores one latest value per stream
//! - **[`ordered_merge`]**: $O(k)$ - buffers items until ordering confirmed ($k$ = buffer size)
//! - **[`with_latest_from`]**: $O(n)$ - stores one value per secondary stream
//! - **[`combine_with_previous`]**: $O(1)$ - stores only previous value
//!
//! ## Latency Considerations
//!
//! - **Ordered operators**: May buffer items waiting for earlier-ordered items
//! - **Unordered operators**: Process items immediately as they arrive
//! - **Combining operators**: Wait for all streams to emit at least once before first emission
//!
//! ## Throughput
//!
//! All operators use lock-free or minimally-locked designs:
//!
//! - Single mutex per operator (not per item)
//! - No blocking operations in hot paths
//! - Efficient polling with `futures::StreamExt`
//!
//! # Return Type Patterns
//!
//! Fluxion operators use two different return type patterns, each chosen for specific
//! reasons related to type erasure, composability, and performance.
//!
//! ## Pattern 1: `impl Stream<Item = T>`
//!
//! **When used:** Lightweight operators with simple transformations
//!
//! **Examples:**
//! - [`ordered_merge`](crate::stream::ordered_merge::ordered_stream_ext::OrderedStreamExt::ordered_merge)
//! - [`map_ordered`](crate::stream::map_ordered::map_ordered_ext::MapOrderedExt::map_ordered)
//! - [`filter_ordered`](crate::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt::filter_ordered)
//!
//! **Benefits:**
//! - Zero-cost abstraction (no boxing)
//! - Compiler can fully optimize the stream pipeline
//! - Type information preserved for further optimizations
//!
//! **Tradeoffs:**
//! - Concrete type exposed in signatures (can be complex)
//! - May increase compile times for deeply nested operators
//!
//! ## Pattern 2: `Pin<Box<dyn Stream<Item = T>>>`
//!
//! **When used:** Operators with dynamic dispatch requirements or complex internal state
//!
//! **Examples:**
//! - [`emit_when`](crate::stream::emit_when::emit_when_ext::EmitWhenExt::emit_when)
//! - [`take_latest_when`](crate::stream::take_latest_when::take_latest_when_ext::TakeLatestWhenExt::take_latest_when)
//! - [`take_while_with`](crate::stream::take_while_with::take_while_ext::TakeWhileExt::take_while_with)
//! - [`combine_latest`](crate::stream::combine_latest::combine_latest_ext::CombineLatestExt::combine_latest)
//! - [`combine_with_previous`](crate::stream::combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt::combine_with_previous)
//!
//! **Benefits:**
//! - Type erasure simplifies signatures
//! - Reduces compile time for complex operator chains
//! - Hides internal implementation details
//!
//! **Tradeoffs:**
//! - Heap allocation (small overhead)
//! - Dynamic dispatch prevents some optimizations
//! - Runtime cost typically negligible compared to async operations
//!
//! **Why used for these operators:**
//! These operators maintain internal state machines with multiple branches and complex
//! lifetime requirements. Type erasure keeps the public API simple while allowing
//! internal flexibility.
//!
//! ## Composability
//!
//! As a user, you typically don't need to worry about these patterns - both compose
//! seamlessly. Each operator returns something that implements `Stream`, so they chain
//! naturally together. For example, combining different operators in a single chain works
//! regardless of their internal implementation patterns.
//!
//! The patterns are implementation details chosen to balance performance, ergonomics,
//! and maintainability.
//!
//! # Common Patterns
//!
//! ## Pattern: Enriching Events with Context
//!
//! Uses [`with_latest_from`](crate::stream::with_latest_from::with_latest_from_ext::WithLatestFromExt::with_latest_from) to combine a primary stream
//! with context from a secondary stream.
//!
//! ```rust
//! use fluxion_rx::stream::with_latest_from::with_latest_from_ext::WithLatestFromExt;
//! use fluxion_test_utils::{
//!     sequenced::Sequenced,
//!     helpers::{unwrap_value, test_channel},
//!     test_stream_ext::TestStreamExt
//! };
//!
//! # async fn example() {
//! // User clicks enriched with latest configuration
//! let (click_tx, clicks) = test_channel::<Sequenced<String>>();
//! let (config_tx, configs) = test_channel::<Sequenced<String>>();
//!
//! let mut enriched = clicks.with_latest_from(
//!     configs,
//!     |state| state.clone()
//! );
//!
//! // Send config first, then click
//! config_tx.unbounded_send(("theme=dark".to_string(), 1).into()).unwrap();
//! click_tx.unbounded_send(("button1".to_string(), 2).into()).unwrap();
//!
//! let result = unwrap_value(Some(enriched.unwrap_next(500).await));
//! assert_eq!(result.values().len(), 2); // Has both click and config
//! # }
//! ```
//!
//! ## Pattern: Merging Multiple Event Sources
//!
//! Uses [`ordered_merge`](crate::stream::ordered_merge::ordered_stream_ext::OrderedStreamExt::ordered_merge) to combine logs from multiple
//! services in temporal order.
//!
//! ```rust
//! use fluxion_rx::stream::ordered_merge::ordered_stream_ext::OrderedStreamExt;
//! use fluxion_test_utils::{
//!     sequenced::Sequenced,
//!     helpers::{unwrap_value, test_channel},
//!     test_stream_ext::TestStreamExt
//! };
//!
//! # async fn example() {
//! // Combine logs from multiple services in temporal order
//! let (service1_tx, service1) = test_channel::<Sequenced<String>>();
//! let (service2_tx, service2) = test_channel::<Sequenced<String>>();
//!
//! let mut unified_log = service1.ordered_merge(vec![service2]);
//!
//! // Send logs with different timestamps
//! service1_tx.unbounded_send(("service1: started".to_string(), 1).into()).unwrap();
//! service2_tx.unbounded_send(("service2: ready".to_string(), 2).into()).unwrap();
//!
//! let first = unwrap_value(Some(unified_log.unwrap_next(500).await));
//! assert_eq!(*first.value(), "service1: started");
//! # }
//! ```
//!
//! ## Pattern: Change Detection
//!
//! Uses [`combine_with_previous`](crate::stream::combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt::combine_with_previous) to detect
//! when values change by comparing with the previous value.
//!
//! ```rust
//! use fluxion_rx::stream::combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt;
//! use fluxion_test_utils::{
//!     sequenced::Sequenced,
//!     helpers::{unwrap_value, test_channel},
//!     test_stream_ext::TestStreamExt
//! };
//!
//! # async fn example() {
//! let (tx, stream) = test_channel::<Sequenced<i32>>();
//!
//! // Pair each value with its previous value
//! let mut paired = stream.combine_with_previous();
//!
//! // Send values
//! tx.unbounded_send((1, 1).into()).unwrap();
//! tx.unbounded_send((1, 2).into()).unwrap(); // Same value
//! tx.unbounded_send((2, 3).into()).unwrap(); // Changed!
//!
//! let result = unwrap_value(Some(paired.unwrap_next(500).await));
//! assert!(result.previous().is_none()); // First has no previous
//!
//! let result = unwrap_value(Some(paired.unwrap_next(500).await));
//! let changed = result.previous().unwrap().value() != result.current().value();
//! assert!(!changed); // 1 == 1, no change
//!
//! let result = unwrap_value(Some(paired.unwrap_next(500).await));
//! let changed = result.previous().unwrap().value() != result.current().value();
//! assert!(changed); // 1 != 2, changed!
//! # }
//! ```
//!
//! ## Pattern: Conditional Processing
//!
//! Uses [`emit_when`](crate::stream::emit_when::emit_when_ext::EmitWhenExt::emit_when) to gate emissions based on a filter stream,
//! only emitting when the condition is satisfied.
//!
//! ```rust
//! use fluxion_rx::stream::emit_when::emit_when_ext::EmitWhenExt;
//! use fluxion_test_utils::{
//!     sequenced::Sequenced,
//!     helpers::{unwrap_value, test_channel},
//!     test_stream_ext::TestStreamExt
//! };
//!
//! # async fn example() {
//! // Send notifications only when enabled
//! let (event_tx, events) = test_channel::<Sequenced<i32>>();
//! let (enabled_tx, enabled) = test_channel::<Sequenced<i32>>();
//!
//! let mut notifications = events.emit_when(
//!     enabled,
//!     |state| state.values().get(1).map(|v| *v > 0).unwrap_or(false)
//! );
//!
//! // Enable notifications
//! enabled_tx.unbounded_send((1, 1).into()).unwrap();
//! // Send event
//! event_tx.unbounded_send((999, 2).into()).unwrap();
//!
//! let result = unwrap_value(Some(notifications.unwrap_next(500).await));
//! assert_eq!(*result.value(), 999);
//! # }
//! ```
//!
//! # Anti-Patterns
//!
//! ## ? Don't: Use `ordered_merge` When Order Doesn't Matter
//!
//! ```text
//! // BAD: Ordering overhead when you don't need it
//! let merged = stream1.ordered_merge(vec![stream2]);
//! ```
//!
//! Use standard futures combinators instead:
//!
//! ```text
//! // GOOD: Use futures::stream::select for unordered merging
//! use futures::stream::select;
//! let merged = select(stream1, stream2);
//! ```
//!
//! ## ? Don't: Use `combine_latest` for All Items
//!
//! ```text
//! // BAD: combine_latest only emits latest, loses intermediate values
//! let combined = stream1.combine_latest(vec![stream2], |_| true);
//! ```
//!
//! Use `ordered_merge` to get all items:
//!
//! ```text
//! // GOOD: ordered_merge emits every item
//! let merged = stream1.ordered_merge(vec![stream2]);
//! ```
//!
//! ## ? Don't: Complex Filter Logic in Operators
//!
//! ```text
//! // BAD: Complex business logic in filter predicate
//! stream1.combine_latest(vec![stream2], |state| {
//!     // 50 lines of complex filtering logic...
//! });
//! ```
//!
//! Extract to well-tested function:
//!
//! ```text
//! // GOOD: Testable, reusable filter logic
//! fn should_emit(state: &CombinedState<i32>) -> bool {
//!     // Clear, testable logic
//!     state.values().iter().all(|&v| v > 0)
//! }
//!
//! stream1.combine_latest(vec![stream2], should_emit);
//! ```
//!
//! # Operator Chaining
//!
//! Fluxion operators are designed to be composed together, creating sophisticated
//! data flows from simple building blocks. The key to successful chaining is
//! understanding how each operator transforms the stream.
//!
//! ## Basic Chaining Pattern
//!
//! ```rust
//! use fluxion_rx::stream::combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt;
//! use fluxion_rx::stream::take_latest_when::take_latest_when_ext::TakeLatestWhenExt;
//! use fluxion_test_utils::{
//!     sequenced::Sequenced,
//!     helpers::{test_channel, unwrap_value},
//!     test_stream_ext::TestStreamExt
//! };
//!
//! async fn example() {
//! let (source_tx, source_stream) = test_channel::<Sequenced<i32>>();
//! let (filter_tx, filter_stream) = test_channel::<Sequenced<i32>>();
//!
//! // Chain: sample when filter emits, then pair with previous value
//! let mut composed = source_stream
//!     .take_latest_when(filter_stream, |_| true)
//!     .combine_with_previous();
//!
//! source_tx.unbounded_send(Sequenced::new(42)).unwrap();
//! filter_tx.unbounded_send(Sequenced::new(1)).unwrap();
//!
//! let item = unwrap_value(Some(composed.unwrap_next(500).await));
//! assert!(item.previous().is_none());
//! assert_eq!(item.current().value(), &42);
//! }
//! ```
//!
//! ## Chaining with Transformation
//!
//! Use [`map_ordered`](crate::stream::map_ordered::map_ordered_ext::MapOrderedExt::map_ordered) and [`filter_ordered`](crate::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt::filter_ordered)
//! to transform streams while preserving temporal ordering:
//!
//! ```rust
//! use fluxion_rx::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt;
//! use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
//! use fluxion_test_utils::{
//!     sequenced::Sequenced,
//!     helpers::{test_channel, unwrap_value},
//!     test_stream_ext::TestStreamExt
//! };
//!
//! async fn example() {
//! let (tx, stream) = test_channel::<Sequenced<i32>>();
//!
//! // Chain: filter positives, map to string
//! let mut composed = stream
//!     .filter_ordered(|&n| n > 0)  // filter_ordered receives &T::Inner
//!     .map_ordered(|seq| Sequenced::new(format!("Value: {}", seq.value())));  // map_ordered receives T
//!
//! tx.unbounded_send(Sequenced::new(-1)).unwrap();
//! tx.unbounded_send(Sequenced::new(5)).unwrap();
//!
//! let result = unwrap_value(Some(composed.unwrap_next(500).await));
//! assert_eq!(*result.value(), "Value: 5");
//! }
//! ```
//!
//! ## Multi-Stream Chaining
//!
//! Combine multiple streams and then process the result:
//!
//! ```rust
//! use fluxion_rx::stream::combine_latest::combine_latest_ext::CombineLatestExt;
//! use fluxion_rx::stream::combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt;
//! use fluxion_test_utils::{
//!     sequenced::Sequenced,
//!     helpers::{test_channel, unwrap_value},
//!     test_stream_ext::TestStreamExt
//! };
//!
//! async fn example() {
//! let (tx1, stream1) = test_channel::<Sequenced<i32>>();
//! let (tx2, stream2) = test_channel::<Sequenced<i32>>();
//!
//! // Chain: combine latest from both streams, then track changes
//! let mut composed = stream1
//!     .combine_latest(vec![stream2], |_| true)
//!     .combine_with_previous();
//!
//! tx1.unbounded_send(Sequenced::new(1)).unwrap();
//! tx2.unbounded_send(Sequenced::new(2)).unwrap();
//!
//! let item = unwrap_value(Some(composed.unwrap_next(500).await));
//! assert!(item.previous().is_none());
//! assert_eq!(item.current().values().len(), 2);
//! }
//! ```
//!
//! ## Key Principles for Chaining
//!
//! 1. **Use extension traits**: Import traits like `MapOrderedExt`, `FilterOrderedExt` for transformations
//! 2. **Order matters**: `combine_with_previous().filter_ordered()` is different from
//!    `filter_ordered().combine_with_previous()`
//! 3. **Type awareness**: Each operator changes the item type - track what flows through
//!    the chain
//! 4. **Test incrementally**: Build complex chains step by step, testing each addition
//!
//! ## Advanced Composition Examples
//!
//! ### 1. Ordered Merge ? Combine With Previous
//!
//! Merge multiple streams in temporal order, then track consecutive values:
//!
//! ```rust
//! use fluxion_rx::stream::combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt;
//! use fluxion_rx::stream::ordered_merge::ordered_stream_ext::OrderedStreamExt;
//! use fluxion_test_utils::{
//!     sequenced::Sequenced,
//!     helpers::{test_channel, unwrap_value},
//!     test_stream_ext::TestStreamExt
//! };
//!
//! async fn example() {
//! let (tx1, stream1) = test_channel::<Sequenced<i32>>();
//! let (tx2, stream2) = test_channel::<Sequenced<i32>>();
//!
//! // Merge streams in temporal order, then pair consecutive values
//! let mut composed = stream1
//!     .ordered_merge(vec![stream2])
//!     .combine_with_previous();
//!
//! tx1.unbounded_send(Sequenced::new(1)).unwrap();
//! let item = unwrap_value(Some(composed.unwrap_next(500).await));
//! assert!(item.previous().is_none());
//! assert_eq!(item.current().value(), &1);
//!
//! tx2.unbounded_send(Sequenced::new(2)).unwrap();
//! let item = unwrap_value(Some(composed.unwrap_next(500).await));
//! assert_eq!(item.previous().unwrap().value(), &1);
//! assert_eq!(item.current().value(), &2);
//! }
//! ```
//!
//! ### 2. Combine Latest ? Combine With Previous
//!
//! Combine latest values from multiple streams, then track state changes:
//!
//! ```rust
//! use fluxion_rx::stream::combine_latest::combine_latest_ext::CombineLatestExt;
//! use fluxion_rx::stream::combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt;
//! use fluxion_test_utils::{
//!     sequenced::Sequenced,
//!     helpers::{test_channel, unwrap_value},
//!     test_stream_ext::TestStreamExt
//! };
//!
//! async fn example() {
//! let (tx1, stream1) = test_channel::<Sequenced<i32>>();
//! let (tx2, stream2) = test_channel::<Sequenced<i32>>();
//!
//! // Combine latest, then track previous combined state
//! let mut composed = stream1
//!     .combine_latest(vec![stream2], |_| true)
//!     .combine_with_previous();
//!
//! tx1.unbounded_send(Sequenced::new(1)).unwrap();
//! tx2.unbounded_send(Sequenced::new(2)).unwrap();
//!
//! let item = unwrap_value(Some(composed.unwrap_next(500).await));
//! assert!(item.previous().is_none());
//! assert_eq!(item.current().values().len(), 2);
//!
//! tx1.unbounded_send(Sequenced::new(3)).unwrap();
//! let item = unwrap_value(Some(composed.unwrap_next(500).await));
//! // Previous state had [1, 2], current has [3, 2]
//! assert!(item.previous().is_some());
//! }
//! ```
//!
//! ### 3. Combine Latest ? Take While With
//!
//! Combine streams and continue only while a condition holds:
//!
//! ```rust
//! use fluxion_rx::stream::combine_latest::combine_latest_ext::CombineLatestExt;
//! use fluxion_rx::stream::take_while_with::take_while_ext::TakeWhileExt;
//! use fluxion_test_utils::{
//!     sequenced::Sequenced,
//!     helpers::{test_channel, unwrap_value},
//!     test_stream_ext::TestStreamExt
//! };
//!
//! async fn example() {
//! let (tx1, stream1) = test_channel::<Sequenced<i32>>();
//! let (tx2, stream2) = test_channel::<Sequenced<i32>>();
//! let (filter_tx, filter_stream) = test_channel::<Sequenced<bool>>();
//!
//! // Combine latest values, but stop when filter becomes false
//! let mut composed = stream1
//!     .combine_latest(vec![stream2], |_| true)
//!     .take_while_with(filter_stream, |f| *f);
//!
//! filter_tx.unbounded_send(Sequenced::new(true)).unwrap();
//! tx1.unbounded_send(Sequenced::new(1)).unwrap();
//! tx2.unbounded_send(Sequenced::new(2)).unwrap();
//!
//! let combined = unwrap_value(Some(composed.unwrap_next(500).await));
//! assert_eq!(combined.values().len(), 2);
//! }
//! ```
//!
//! ### 4. Ordered Merge ? Take While With
//!
//! Merge streams in order and terminate based on external condition:
//!
//! ```rust
//! use fluxion_rx::stream::ordered_merge::ordered_stream_ext::OrderedStreamExt;
//! use fluxion_rx::stream::take_while_with::take_while_ext::TakeWhileExt;
//! use fluxion_test_utils::{
//!     sequenced::Sequenced,
//!     helpers::{test_channel, unwrap_value},
//!     test_stream_ext::TestStreamExt
//! };
//!
//! async fn example() {
//! let (tx1, stream1) = test_channel::<Sequenced<i32>>();
//! let (tx2, stream2) = test_channel::<Sequenced<i32>>();
//! let (filter_tx, filter_stream) = test_channel::<Sequenced<bool>>();
//!
//! // Merge all values in order, but stop when filter says so
//! let mut composed = stream1
//!     .ordered_merge(vec![stream2])
//!     .take_while_with(filter_stream, |f| *f);
//!
//! filter_tx.unbounded_send(Sequenced::new(true)).unwrap();
//! tx1.unbounded_send(Sequenced::new(1)).unwrap();
//!
//! let item = unwrap_value(Some(composed.unwrap_next(500).await)).value().clone();
//! assert_eq!(item, 1);
//!
//! tx2.unbounded_send(Sequenced::new(2)).unwrap();
//! let item = unwrap_value(Some(composed.unwrap_next(500).await)).value().clone();
//! assert_eq!(item, 2);
//! }
//! ```
//!
//! ### 5. Take Latest When ? Combine With Previous
//!
//! Sample latest value on trigger, then pair with previous sampled value:
//!
//! ```rust
//! use fluxion_rx::stream::combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt;
//! use fluxion_rx::stream::take_latest_when::take_latest_when_ext::TakeLatestWhenExt;
//! use fluxion_test_utils::{
//!     sequenced::Sequenced,
//!     helpers::{test_channel, unwrap_value},
//!     test_stream_ext::TestStreamExt
//! };
//!
//! async fn example() {
//! let (source_tx, source_stream) = test_channel::<Sequenced<i32>>();
//! let (filter_tx, filter_stream) = test_channel::<Sequenced<i32>>();
//!
//! // Sample source when filter emits, then track consecutive samples
//! let mut composed = source_stream
//!     .take_latest_when(filter_stream, |_| true)
//!     .combine_with_previous();
//!
//! source_tx.unbounded_send(Sequenced::new(42)).unwrap();
//! filter_tx.unbounded_send(Sequenced::new(0)).unwrap();
//!
//! let item = unwrap_value(Some(composed.unwrap_next(500).await));
//! assert!(item.previous().is_none());
//! assert_eq!(item.current().value(), &42);
//!
//! source_tx.unbounded_send(Sequenced::new(99)).unwrap();
//! let item = unwrap_value(Some(composed.unwrap_next(500).await));
//! assert_eq!(item.previous().unwrap().value(), &42);
//! assert_eq!(item.current().value(), &99);
//! }
//! ```
//!
//! These patterns demonstrate how Fluxion operators compose to create sophisticated
//! data flows. See the composition tests in the source repository for more examples.
//!
//! [`map_ordered`]: crate::stream::map_ordered::map_ordered_ext::MapOrderedExt::map_ordered
//! [`filter_ordered`]: crate::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt::filter_ordered
//!
//! # Getting Started
//!
//! Add to your `Cargo.toml`:
//!
//! ```toml
//! [dependencies]
//! fluxion-stream = { path = "../fluxion-stream" }
//! tokio = { version = "1.48", features = ["sync", "rt"] }
//! futures = "0.3"
//! ```
//!
//! See individual operator documentation for detailed examples.
//!
//! [`combine_latest`]: crate::stream::combine_latest::combine_latest_ext::CombineLatestExt::combine_latest
//! [`with_latest_from`]: crate::stream::with_latest_from::with_latest_from_ext::WithLatestFromExt::with_latest_from
//! [`ordered_merge`]: crate::stream::ordered_merge::ordered_stream_ext::OrderedStreamExt::ordered_merge
//! [`emit_when`]: crate::stream::emit_when::emit_when_ext::EmitWhenExt::emit_when
//! [`take_latest_when`]: crate::stream::take_latest_when::take_latest_when_ext::TakeLatestWhenExt::take_latest_when
//! [`take_while_with`]: crate::stream::take_while_with::take_while_ext::TakeWhileExt::take_while_with
//! [`combine_with_previous`]: crate::stream::combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt::combine_with_previous

pub mod combine_latest;
pub mod combine_with_previous;
pub mod combined_state;
pub mod distinct_until_changed;
pub mod distinct_until_changed_by;
pub mod emit_when;
pub mod filter_ordered;
pub mod into_fluxion_stream;
pub mod map_ordered;
pub mod merge_with;
pub mod on_error;
pub mod ordered_merge;
#[cfg(any(
    feature = "runtime-tokio",
    feature = "runtime-smol",
    feature = "runtime-async-std",
    target_arch = "wasm32"
))]
pub mod partition;
pub mod sample_ratio;
pub mod scan_ordered;
#[cfg(any(
    feature = "runtime-tokio",
    feature = "runtime-smol",
    feature = "runtime-async-std",
    target_arch = "wasm32"
))]
pub mod share;
pub mod skip_items;
pub mod start_with;
pub mod take_items;
pub mod take_latest_when;
pub mod take_while_with;
pub mod tap;
pub mod window_by_count;
pub mod with_latest_from;
pub mod with_previous;

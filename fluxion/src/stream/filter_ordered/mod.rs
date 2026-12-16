// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

/// Extension trait providing the `filter_ordered` operator for streams.
///
/// This trait allows any stream of `StreamItem<T>` to filter items while
/// preserving temporal ordering semantics.
///
/// Use [`FilterOrderedExt::filter_ordered`](crate::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt::filter_ordered) to use this operator.
///
/// # Behavior
///
/// - Predicate receives a reference to the **inner value** (`&T::Inner`), not the full wrapper
/// - Only items where predicate returns `true` are emitted
/// - Filtered items preserve their original temporal order
/// - Errors are passed through unchanged
///
/// # Arguments
///
/// * `predicate` - A function that takes `&T::Inner` and returns `true` to keep the item
///
/// # Returns
///
/// A stream of `StreamItem<T>` containing only items that passed the filter
///
/// # Examples
///
/// ```rust
/// use fluxion_rx::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt;
/// use fluxion_rx::stream::into_fluxion_stream::into_fluxion_stream::IntoFluxionStream;
/// use fluxion_test_utils::sequenced::Sequenced;
/// use futures::StreamExt;
///
/// # async fn example() {
/// let (tx, rx) = async_channel::unbounded();
/// let stream = rx.into_fluxion_stream();
///
/// // Filter for even numbers
/// let mut evens = stream.filter_ordered(|&n| n % 2 == 0);
///
/// tx.try_send(Sequenced::new(1)).unwrap();
/// tx.try_send(Sequenced::new(2)).unwrap();
/// tx.try_send(Sequenced::new(3)).unwrap();
/// tx.try_send(Sequenced::new(4)).unwrap();
///
/// assert_eq!(evens.next().await.unwrap().unwrap().into_inner(), 2);
/// assert_eq!(evens.next().await.unwrap().unwrap().into_inner(), 4);
/// # }
/// ```
///
/// # Use Cases
///
/// - **Threshold Filtering**: Remove values outside acceptable ranges
/// - **Type-Based Filtering**: Select specific enum variants
/// - **Conditional Processing**: Process only relevant events
/// - **Noise Reduction**: Remove unwanted data from streams
///
/// # Errors
///
/// This operator does not produce errors under normal operation. The predicate function receives
/// unwrapped values, and any errors from upstream are passed through unchanged.
///
/// # See Also
///
/// - [`MapOrderedExt::map_ordered`](crate::stream::map_ordered::map_ordered_ext::MapOrderedExt::map_ordered) - Transform items
/// - [`EmitWhenExt::emit_when`](crate::stream::emit_when::emit_when_ext::EmitWhenExt::emit_when) - Filter based on secondary stream
/// - [`TakeWhileExt::take_while_with`](crate::stream::take_while_with::take_while_ext::TakeWhileExt::take_while_with) - Filter until condition fails
pub mod filter_ordered_ext;

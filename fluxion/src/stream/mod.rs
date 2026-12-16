// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

//! The stream operators, each an extension trait on a stream of [`StreamItem`]s.
//!
//! Every operator's reference -- its behaviour, errors, emitted timestamp and runtimes, with an example -- is
//! on its trait method. Operators that combine streams merge them by timestamp, through the ordered merge of
//! [`IndexedOrderedMerge`](crate::ordered_merge::indexed_ordered_merge::IndexedOrderedMerge). A channel becomes
//! a stream through [`IntoFluxionStream`](into_fluxion_stream::into_fluxion_stream::IntoFluxionStream).
//!
//! [`StreamItem`]: fluxion_core::stream_item::StreamItem
//!
//! | Combining | emits |
//! |---|---|
//! | [`ordered_merge`](ordered_merge::ordered_stream_ext::OrderedStreamExt::ordered_merge) | every item of several streams, merged by timestamp |
//! | [`merge_with`](merge_with::merged_stream::MergedStream::merge_with) | several streams merged, each value mapped through a state they share |
//! | [`combine_latest`](combine_latest::combine_latest_ext::CombineLatestExt::combine_latest) | the latest value of every stream, each time one emits, once all have |
//! | [`with_latest_from`](with_latest_from::with_latest_from_ext::WithLatestFromExt::with_latest_from) | for each value, a selector over it and another stream's latest value |
//! | [`start_with`](start_with::start_with_ext::StartWithExt::start_with) | given items first, then the stream's |
//!
//! | Filtering | emits |
//! |---|---|
//! | [`filter_ordered`](filter_ordered::filter_ordered_ext::FilterOrderedExt::filter_ordered) | the values that pass a predicate |
//! | [`take_items`](take_items::take_items_ext::TakeItemsExt::take_items) | the first `n` items, then the end |
//! | [`skip_items`](skip_items::skip_items_ext::SkipItemsExt::skip_items) | every item after the first `n` |
//! | [`distinct_until_changed`](distinct_until_changed::distinct_until_changed_ext::DistinctUntilChangedExt::distinct_until_changed) | each value that differs from the last one emitted |
//! | [`distinct_until_changed_by`](distinct_until_changed_by::distinct_until_changed_by_ext::DistinctUntilChangedByExt::distinct_until_changed_by) | the same, by a comparer |
//!
//! | Gating | emits |
//! |---|---|
//! | [`take_latest_when`](take_latest_when::take_latest_when_ext::TakeLatestWhenExt::take_latest_when) | the latest value, each time another stream passes a predicate |
//! | [`emit_when`](emit_when::emit_when_ext::EmitWhenExt::emit_when) | the latest value, whenever it and another stream's pass a predicate |
//! | [`take_while_with`](take_while_with::take_while_ext::TakeWhileExt::take_while_with) | the values, while another stream's latest value passes a predicate |
//! | [`sample_ratio`](sample_ratio::sample_ratio_ext::SampleRatioExt::sample_ratio) | each value with a given probability, from a seeded generator |
//!
//! | Transforming | emits |
//! |---|---|
//! | [`map_ordered`](map_ordered::map_ordered_ext::MapOrderedExt::map_ordered) | a new timestamped item from each value |
//! | [`scan_ordered`](scan_ordered::scan_ordered_ext::ScanOrderedExt::scan_ordered) | an accumulator's result over all the values so far |
//! | [`combine_with_previous`](combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt::combine_with_previous) | each value paired with the one before it |
//! | [`window_by_count`](window_by_count::window_by_count_ext::WindowByCountExt::window_by_count) | the values gathered into windows of `n` |
//!
//! | Utility | emits |
//! |---|---|
//! | [`tap`](tap::tap_ext::TapExt::tap) | every item unchanged, each value shown to a closure |
//! | [`on_error`](on_error::on_error_ext::OnErrorExt::on_error) | every item, each error handed to a handler that may consume it |
//! | `partition` | two streams, split by a predicate, on a spawned task; not on Embassy |
//! | `share` | one read of a stream, handed to every subscriber, on a spawned task; not on Embassy |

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

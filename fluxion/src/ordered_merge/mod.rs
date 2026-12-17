// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

//! A generic ordered merge of streams: one item held per stream, the smallest ready one first.
//!
//! See [`OrderedMerge`](ordered_merge::OrderedMerge) and
//! [`IndexedOrderedMerge`](indexed_ordered_merge::IndexedOrderedMerge).

pub mod indexed_ordered_merge;
#[allow(clippy::module_inception)]
pub mod ordered_merge;

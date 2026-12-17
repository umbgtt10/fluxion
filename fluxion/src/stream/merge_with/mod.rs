// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

//! Merges streams into one, mapping each value through a state they share.
//! See [`MergedStream::merge_with`](merged_stream::MergedStream::merge_with).

pub mod deferred_apply;
pub mod deferred_value;
pub mod merged_stream;

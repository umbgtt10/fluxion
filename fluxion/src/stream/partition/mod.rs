// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

//! `partition`: splits a stream in two by a predicate, on a spawned task.
//!
//! See [`PartitionExt::partition`](partition_ext::PartitionExt::partition).

pub mod partition_ext;
pub mod partitioned;
pub mod partitioned_stream;

// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use alloc::vec;
use alloc::vec::Vec;
use core::fmt::Debug;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::timestamped::Timestamped;

/// The latest value of each stream, kept by
/// [`combine_latest`](crate::stream::combine_latest::combine_latest_ext::CombineLatestExt::combine_latest)
/// to build each `CombinedState` from.
#[derive(Clone, Debug)]
pub struct IntermediateState<V>
where
    V: Clone + Ord + Timestamped + MaybeSend + MaybeSync + 'static,
{
    state: Vec<Option<V>>,
    ordered_values: Vec<V>,
    stream_index_to_position: Vec<usize>,
    is_initialized: bool,
    last_timestamp: Option<V::Timestamp>,
}

impl<V> IntermediateState<V>
where
    V: Clone + Ord + Timestamped + MaybeSend + MaybeSync + 'static,
{
    pub fn new(num_streams: usize) -> Self {
        Self {
            state: vec![None; num_streams],
            ordered_values: Vec::new(),
            stream_index_to_position: vec![0; num_streams],
            is_initialized: false,
            last_timestamp: None,
        }
    }

    pub const fn get_ordered_values(&self) -> &Vec<V> {
        &self.ordered_values
    }

    pub fn insert(&mut self, index: usize, value: V) {
        self.last_timestamp = Some(value.timestamp());
        self.state[index] = Some(value.clone());

        if !self.is_initialized && self.is_complete() {
            let mut indexed_values: Vec<(usize, V)> = self
                .state
                .iter()
                .enumerate()
                .filter_map(|(i, opt)| opt.as_ref().map(|v| (i, v.clone())))
                .collect();

            indexed_values.sort_by_key(|(stream_idx, _)| *stream_idx);

            self.ordered_values = indexed_values.iter().map(|(_, v)| v.clone()).collect();

            for (position, (stream_idx, _)) in indexed_values.iter().enumerate() {
                self.stream_index_to_position[*stream_idx] = position;
            }

            self.is_initialized = true;
        } else if self.is_initialized {
            let position = self.stream_index_to_position[index];
            if position < self.ordered_values.len() {
                self.ordered_values[position] = value;
            }
        }
    }

    pub fn is_complete(&self) -> bool {
        self.state.iter().all(Option::is_some)
    }

    pub fn last_timestamp(&self) -> Option<V::Timestamp> {
        self.last_timestamp
    }
}

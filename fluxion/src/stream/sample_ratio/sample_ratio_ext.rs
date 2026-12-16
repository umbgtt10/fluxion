// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use core::fmt::Debug;
use fastrand::Rng;
use fluxion_core::fluxion::Fluxion;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use futures::future::ready;
use futures::{Stream, StreamExt};

pub trait SampleRatioExt<T>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    fn sample_ratio(
        self,
        ratio: f64,
        seed: u64,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync
    where
        Self: Unpin + MaybeSend + MaybeSync + 'static;
}

impl<S, T> SampleRatioExt<T> for S
where
    S: Stream<Item = StreamItem<T>>,
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    fn sample_ratio(
        self,
        ratio: f64,
        seed: u64,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync
    where
        Self: Unpin + MaybeSend + MaybeSync + 'static,
    {
        assert!(
            (0.0..=1.0).contains(&ratio),
            "sample_ratio: ratio must be between 0.0 and 1.0, got {ratio}"
        );

        let mut rng = Rng::with_seed(seed);

        self.filter_map(move |item| {
            ready(match item {
                StreamItem::Value(value) => {
                    if rng.f64() < ratio {
                        Some(StreamItem::Value(value))
                    } else {
                        None
                    }
                }
                StreamItem::Error(e) => Some(StreamItem::Error(e)),
            })
        })
    }
}

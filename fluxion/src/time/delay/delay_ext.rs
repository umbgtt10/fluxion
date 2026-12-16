// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::runtime::Runtime;
use crate::time::default_runtime::DefaultRuntime;
use crate::time::delay::delay_stream::DelayStream;
use core::fmt::Debug;
use core::time::Duration;
use fluxion_core::fluxion::Fluxion;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use futures::Stream;

pub trait DelayExt<T, R>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + 'static,
    R: Runtime,
{
    /// Delays each emission by the specified duration.
    ///
    /// Each item is delayed independently - the delay is applied to each item
    /// as it arrives. Errors are passed through without delay to ensure timely
    /// error propagation.
    ///
    /// Timer is automatically selected based on runtime features.
    ///
    /// # Arguments
    ///
    /// * `duration` - The duration by which to delay each emission
    fn delay(self, duration: Duration)
        -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync;
}

impl<S, T> DelayExt<T, DefaultRuntime> for S
where
    S: Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync,
    T: Fluxion<Timestamp = <DefaultRuntime as Runtime>::Instant> + MaybeSend + MaybeSync,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
{
    fn delay(
        self,
        duration: Duration,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync {
        DelayStream::<S, T, DefaultRuntime>::new(self, duration)
    }
}

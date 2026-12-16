// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::runtime::runtime::Runtime;
use crate::time::default_runtime::DefaultRuntime;
use crate::time::timeout::timeout_stream::TimeoutStream;
#[cfg(not(feature = "std"))]
#[allow(unused_imports)]
use alloc::boxed::Box;
use core::fmt::Debug;
use core::time::Duration;
use fluxion_core::fluxion::Fluxion;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use futures::Stream;

pub trait TimeoutExt<T, R>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + 'static,
    R: Runtime,
{
    /// Errors if the stream does not emit any value within the specified duration.
    ///
    /// The timeout operator monitors the time interval between emissions from the source stream.
    /// If the source stream does not emit any value within the specified duration, the operator
    /// emits a `FluxionError::TimeoutError` with "Timeout" context and terminates the stream.
    ///
    /// - If the source emits a value, the timer is reset.
    /// - If the source completes, the timeout operator completes.
    /// - If the source errors, the error is passed through.
    ///
    /// # Arguments
    ///
    /// * `duration` - The timeout duration
    fn timeout(
        self,
        duration: Duration,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync;
}

impl<S, T> TimeoutExt<T, DefaultRuntime> for S
where
    S: Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync,
    T: Fluxion<Timestamp = <DefaultRuntime as Runtime>::Instant> + MaybeSend + MaybeSync,
    T::Inner: Clone + Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
{
    fn timeout(
        self,
        duration: Duration,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync {
        Box::pin(TimeoutStream::<S, T, DefaultRuntime>::new(self, duration))
    }
}

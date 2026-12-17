// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use alloc::boxed::Box;
use fluxion_core::fluxion_mutex::FluxionMutex;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_sync::MaybeSync;

/// The update a value makes to a
/// [`MergedStream`](crate::stream::merge_with::merged_stream::MergedStream)'s state, held until
/// the value leaves the merge.
///
/// [`merge_with`](crate::stream::merge_with::merged_stream::MergedStream::merge_with) builds one
/// per value, from the value and its input's function, and the stream applies it as it emits the
/// value: the state changes in the order the values are emitted. Every
/// `FnOnce(&FluxionMutex<State>) -> Out` is one.
///
/// # Example
///
/// ```
/// use fluxion_core::fluxion_mutex::FluxionMutex;
/// use fluxion_rx::stream::merge_with::deferred_apply::DeferredApply;
///
/// let state = FluxionMutex::new(10);
/// let update: Box<dyn DeferredApply<i32, i32>> = Box::new(|state: &FluxionMutex<i32>| {
///     let mut total = state.lock();
///     *total += 5;
///     *total
/// });
///
/// assert_eq!(update.apply(&state), 15);
/// assert_eq!(*state.lock(), 15);
/// ```
pub trait DeferredApply<State, Out>: MaybeSend + MaybeSync {
    /// Makes the update to `state` and returns the value to emit.
    fn apply(self: Box<Self>, state: &FluxionMutex<State>) -> Out;
}

impl<State, Out, F> DeferredApply<State, Out> for F
where
    F: FnOnce(&FluxionMutex<State>) -> Out + MaybeSend + MaybeSync,
{
    fn apply(self: Box<Self>, state: &FluxionMutex<State>) -> Out {
        (*self)(state)
    }
}

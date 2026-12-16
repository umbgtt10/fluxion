// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::stream::with_previous::WithPrevious;
use alloc::boxed::Box;
use core::fmt::Debug;
use fluxion_core::fluxion::Fluxion;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use futures::{future::ready, Stream, StreamExt};

pub trait CombineWithPreviousExt<T>: Stream<Item = StreamItem<T>> + Sized
where
    T: Fluxion,
    T::Inner: Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    fn combine_with_previous(
        self,
    ) -> impl Stream<Item = StreamItem<WithPrevious<T>>> + MaybeSend + MaybeSync;
}

impl<T, S> CombineWithPreviousExt<T> for S
where
    S: Stream<Item = StreamItem<T>> + Sized + MaybeSend + MaybeSync + 'static,
    T: Fluxion,
    T::Inner: Debug + Ord + Unpin + MaybeSend + MaybeSync + 'static,
    T::Timestamp: Debug + Ord + Copy + MaybeSend + MaybeSync + 'static,
{
    fn combine_with_previous(
        self,
    ) -> impl Stream<Item = StreamItem<WithPrevious<T>>> + MaybeSend + MaybeSync {
        Box::pin(
            self.scan(None, |state: &mut Option<T>, item: StreamItem<T>| {
                ready(Some(match item {
                    StreamItem::Value(current) => {
                        let previous = state.take();
                        *state = Some(current.clone());
                        StreamItem::Value(WithPrevious::new(previous, current))
                    }
                    StreamItem::Error(e) => StreamItem::Error(e),
                }))
            }),
        )
    }
}

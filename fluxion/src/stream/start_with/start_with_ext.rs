// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use alloc::vec::Vec;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use futures::{stream::iter, Stream, StreamExt};

pub trait StartWithExt<T>: Stream<Item = StreamItem<T>> + Sized {
    fn start_with(
        self,
        initial_values: Vec<StreamItem<T>>,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync;
}

impl<S, T> StartWithExt<T> for S
where
    S: Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync,
    T: MaybeSend + MaybeSync,
{
    fn start_with(
        self,
        initial_values: Vec<StreamItem<T>>,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync {
        let initial_stream = iter(initial_values);
        initial_stream.chain(self)
    }
}

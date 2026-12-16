// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use futures::{Stream, StreamExt};

pub trait TakeItemsExt<T>: Stream<Item = StreamItem<T>> + Sized {
    fn take_items(self, n: usize) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync;
}

impl<S, T> TakeItemsExt<T> for S
where
    S: Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync,
{
    fn take_items(self, n: usize) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync {
        StreamExt::take(self, n)
    }
}

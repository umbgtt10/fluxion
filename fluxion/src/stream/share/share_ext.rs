// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::stream::share::fluxion_shared::FluxionShared;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use futures::Stream;

pub trait ShareExt<T: Clone + MaybeSend + MaybeSync + 'static>:
    Stream<Item = StreamItem<T>>
{
    fn share(self) -> FluxionShared<T>
    where
        Self: Unpin + MaybeSend + MaybeSync + 'static;
}

impl<S, T> ShareExt<T> for S
where
    S: Stream<Item = StreamItem<T>>,
    T: Clone + MaybeSend + MaybeSync + 'static,
{
    fn share(self) -> FluxionShared<T>
    where
        Self: Unpin + MaybeSend + MaybeSync + 'static,
    {
        FluxionShared::new(self)
    }
}

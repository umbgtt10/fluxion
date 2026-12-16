// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use futures::future::ready;
use futures::{Stream, StreamExt};

pub trait OnErrorExt<T>: Stream<Item = StreamItem<T>> + Sized {
    fn on_error<F>(self, handler: F) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync
    where
        F: FnMut(&FluxionError) -> bool + MaybeSend + MaybeSync + 'static,
        Self: MaybeSend + MaybeSync + 'static;
}

impl<S, T> OnErrorExt<T> for S
where
    S: Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync + 'static,
    T: MaybeSend + MaybeSync + 'static,
{
    fn on_error<F>(
        self,
        mut handler: F,
    ) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync
    where
        F: FnMut(&FluxionError) -> bool + MaybeSend + MaybeSync + 'static,
    {
        self.filter_map(move |item| {
            ready(match item {
                StreamItem::Error(err) => {
                    if handler(&err) {
                        None
                    } else {
                        Some(StreamItem::Error(err))
                    }
                }
                other => Some(other),
            })
        })
    }
}

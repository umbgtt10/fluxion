// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use alloc::boxed::Box;
use async_channel::Receiver;
use core::fmt::Debug;
use core::pin::Pin;
use fluxion_core::maybe_send::MaybeSend;
use fluxion_core::maybe_send_stream::MaybeSendStream;
use fluxion_core::maybe_sync::MaybeSync;
use fluxion_core::stream_item::StreamItem;
use fluxion_core::timestamped::Timestamped;
use futures::{Stream, StreamExt};

pub trait IntoFluxionStream<T> {
    fn into_fluxion_stream(self) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync;

    fn into_fluxion_stream_map<U, F>(
        self,
        mapper: F,
    ) -> Pin<Box<dyn MaybeSendStream<Item = StreamItem<U>>>>
    where
        F: FnMut(T) -> U + 'static + MaybeSend + MaybeSync,
        U: Timestamped + Clone + Debug + Ord + Unpin + 'static + MaybeSend + MaybeSync;
}

impl<T: 'static + MaybeSend + MaybeSync> IntoFluxionStream<T> for Receiver<T> {
    fn into_fluxion_stream(self) -> impl Stream<Item = StreamItem<T>> + MaybeSend + MaybeSync {
        Box::pin(self.map(StreamItem::Value))
    }

    fn into_fluxion_stream_map<U, F>(
        self,
        mut mapper: F,
    ) -> Pin<Box<dyn MaybeSendStream<Item = StreamItem<U>>>>
    where
        F: FnMut(T) -> U + 'static + MaybeSend + MaybeSync,
        U: Timestamped + Clone + Debug + Ord + Unpin + 'static + MaybeSend + MaybeSync,
    {
        Box::pin(self.map(move |value| StreamItem::Value(mapper(value))))
    }
}

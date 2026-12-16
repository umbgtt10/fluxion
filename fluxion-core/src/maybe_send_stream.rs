// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::maybe_send::MaybeSend;
use crate::maybe_sync::MaybeSync;
use futures::Stream;

pub trait MaybeSendStream: Stream + MaybeSend + MaybeSync {}

impl<S: Stream + MaybeSend + MaybeSync + ?Sized> MaybeSendStream for S {}

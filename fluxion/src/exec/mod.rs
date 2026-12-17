// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

//! Running an async handler on the items of a stream.
//!
//! - [`SubscribeExt::subscribe`] runs the handler on every item, one at a time,
//!   inline in the task that awaits it.
//! - `SubscribeLatestExt::subscribe_latest` runs it on a spawned task, on the
//!   latest item: items that arrive while a handler runs replace one another,
//!   and the last of them is handled next. The handler in flight is never
//!   cancelled.
//!
//! Both consume the stream and resolve to `Ok(())` once it has ended. Both take
//! the handler, a required error callback that receives every `Err` the handler
//! returns -- neither stops at one -- and an optional
//! [`CancellationToken`](fluxion_core::cancellation_token::CancellationToken),
//! which they hand to the handler and never cancel themselves.
//!
//! `subscribe_latest` spawns, so it is compiled only with `runtime-tokio`,
//! `runtime-smol` or `runtime-async-std`, or on `wasm32`: not under Embassy
//! alone. `subscribe` is compiled under every runtime.
//!
//! [`SubscribeExt::subscribe`]: crate::exec::subscribe::subscribe_ext::SubscribeExt::subscribe

pub mod subscribe;
#[cfg(any(
    feature = "runtime-tokio",
    feature = "runtime-smol",
    feature = "runtime-async-std",
    target_arch = "wasm32"
))]
pub mod subscribe_latest;

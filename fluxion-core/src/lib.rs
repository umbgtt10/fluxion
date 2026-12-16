// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

#![cfg_attr(not(feature = "std"), no_std)]
extern crate alloc;

pub mod cancellation_token;
pub mod fluxion;
pub mod fluxion_error;
pub mod fluxion_mutex;
#[cfg(feature = "alloc")]
pub mod fluxion_subject;
pub mod has_timestamp;
pub mod into_stream;
pub mod maybe_send;
pub mod maybe_send_stream;
pub mod maybe_sync;
pub mod stream_item;
pub mod subject_error;
pub mod timestamped;

pub use self::cancellation_token::CancellationToken;
pub use self::fluxion::Fluxion;
pub use self::fluxion_error::{FluxionError, Result, ResultExt};
#[cfg(feature = "alloc")]
pub use self::fluxion_subject::FluxionSubject;
pub use self::has_timestamp::HasTimestamp;
pub use self::into_stream::IntoStream;
pub use self::stream_item::StreamItem;
pub use self::subject_error::SubjectError;
pub use self::timestamped::Timestamped;

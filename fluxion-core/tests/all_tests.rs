// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

#[cfg(all(feature = "multi-threaded", not(target_arch = "wasm32")))]
pub mod cancellation_token_tests;
#[cfg(all(feature = "multi-threaded", not(target_arch = "wasm32")))]
pub mod cancelled_tests;
pub mod fluxion_error_tests;
pub mod fluxion_mutex_tests;
#[cfg(all(feature = "multi-threaded", not(target_arch = "wasm32")))]
pub mod fluxion_subject_tests;
#[cfg(not(feature = "multi-threaded"))]
pub mod has_timestamp_tests;
pub mod stream_item_tests;
pub mod subject_error_tests;

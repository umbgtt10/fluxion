// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

#[cfg(all(not(feature = "runtime-async-std"), not(feature = "runtime-smol")))]
pub mod debounce_ext_tests;
pub mod debounce_stream_tests;

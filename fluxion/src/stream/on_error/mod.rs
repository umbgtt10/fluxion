// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

//! `on_error`: hands each error of a stream to a handler, which consumes it or passes it on.
//!
//! See [`OnErrorExt::on_error`](on_error_ext::OnErrorExt::on_error).

pub mod on_error_ext;

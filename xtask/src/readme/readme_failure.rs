// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadmeFailure {
    MarkerMissing { marker: String },
    OutOfSync,
    Unreadable { path: String, reason: String },
}

impl fmt::Display for ReadmeFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MarkerMissing { marker } => write!(formatter, "the README has no {marker}"),
            Self::OutOfSync => write!(
                formatter,
                "the README's examples are out of sync -- run: cargo xtask readme"
            ),
            Self::Unreadable { path, reason } => {
                write!(formatter, "could not read {path}: {reason}")
            }
        }
    }
}

// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use std::fmt;

// Why crap4rust's output yielded no report: no JSON object in it at all, or one
// that does not parse as the report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReportFailure {
    NotFound,
    Unparseable { reason: String },
}

impl fmt::Display for ReportFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => write!(
                formatter,
                "could not find a JSON report in crap4rust's output"
            ),
            Self::Unparseable { reason } => {
                write!(formatter, "could not parse crap4rust JSON: {reason}")
            }
        }
    }
}

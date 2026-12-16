// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::crap::crap_report_parser::CrapReportParser;
use crate::gates::crap_gate::CrapGate;
use crate::process::command_runner::CommandRunner;

// The CRAP gates of stage 2, one a package. crap4rust names the report it
// writes after every package it measures, joined, and many crates
// in one call asked for a name longer than a filesystem takes; one call a
// package keeps it short, and each package's summary on a line of its own.
pub struct CrapSweep<'a> {
    runner: &'a dyn CommandRunner,
    parser: &'a CrapReportParser,
    manifest_path: String,
    threshold: String,
}

impl<'a> CrapSweep<'a> {
    pub fn new(
        runner: &'a dyn CommandRunner,
        parser: &'a CrapReportParser,
        manifest_path: String,
        threshold: String,
    ) -> Self {
        Self {
            runner,
            parser,
            manifest_path,
            threshold,
        }
    }

    // One gate a package, in the order given.
    pub fn gates(&self, packages: &[String]) -> Vec<CrapGate<'a>> {
        packages
            .iter()
            .map(|package| {
                CrapGate::new(
                    self.runner,
                    self.parser,
                    self.manifest_path.clone(),
                    vec![package.clone()],
                    self.threshold.clone(),
                )
            })
            .collect()
    }
}

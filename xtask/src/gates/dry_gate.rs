// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::gates::gate::Gate;
use crate::gates::gate_failure::GateFailure;
use crate::process::command_runner::CommandRunner;

const BINARY: &str = "cargo-dry4rust";
const CEILING_EXCEEDED: i32 = 1;

pub struct DryGate<'a> {
    runner: &'a dyn CommandRunner,
    path: String,
    excluded: Vec<String>,
    baseline: String,
    min_nodes: String,
}

impl<'a> DryGate<'a> {
    pub fn new(
        runner: &'a dyn CommandRunner,
        path: String,
        excluded: Vec<String>,
        baseline: String,
        min_nodes: String,
    ) -> Self {
        Self {
            runner,
            path,
            excluded,
            baseline,
            min_nodes,
        }
    }
}

impl Gate for DryGate<'_> {
    fn label(&self) -> String {
        String::from("Duplication")
    }

    fn run(&self) -> Result<(), GateFailure> {
        if !self.runner.is_available(BINARY) {
            return Err(GateFailure::NotInstalled {
                binary: String::from(BINARY),
            });
        }

        // The excluded paths, then every test: a test's arrangement is meant to
        // be read where it stands. Zero ceilings against the baseline: what the
        // baseline records was here before the gate was, and anything beyond it
        // is what a change added. The baseline was recorded at this floor and
        // only matches at this floor.
        let excluded = self
            .excluded
            .iter()
            .flat_map(|path| [String::from("--exclude"), path.clone()]);
        let scope = [
            String::from("dry4rust"),
            String::from("--path"),
            self.path.clone(),
        ]
        .into_iter()
        .chain(excluded);
        let check = [
            String::from("--exclude"),
            String::from("tests"),
            String::from("--exclude-tests"),
            String::from("--baseline"),
            self.baseline.clone(),
            String::from("--min-nodes"),
            self.min_nodes.clone(),
            String::from("check"),
            String::from("--max-exact"),
            String::from("0"),
            String::from("--max-near"),
            String::from("0"),
        ];
        let args: Vec<String> = scope.chain(check).collect();

        // 1 is the tool's own "a ceiling was exceeded"; 2 is a configuration or a
        // baseline it refused, which means it measured nothing.
        match self.runner.run_streaming("cargo", &args)? {
            Some(0) => Ok(()),
            Some(CEILING_EXCEEDED) => Err(GateFailure::DuplicationAdded {
                baseline: self.baseline.clone(),
            }),
            code => Err(GateFailure::CouldNotRun { exit_code: code }),
        }
    }
}

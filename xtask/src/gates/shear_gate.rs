// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::gates::gate::Gate;
use crate::gates::gate_failure::GateFailure;
use crate::process::command_runner::CommandRunner;

const BINARY: &str = "cargo-shear";
const FOUND: i32 = 1;

pub struct ShearGate<'a> {
    runner: &'a dyn CommandRunner,
    workspace_root: String,
}

impl<'a> ShearGate<'a> {
    pub fn new(runner: &'a dyn CommandRunner, workspace_root: String) -> Self {
        Self {
            runner,
            workspace_root,
        }
    }
}

impl Gate for ShearGate<'_> {
    fn label(&self) -> String {
        String::from("Unused dependencies")
    }

    fn run(&self) -> Result<(), GateFailure> {
        if !self.runner.is_available(BINARY) {
            return Err(GateFailure::NotInstalled {
                binary: String::from(BINARY),
            });
        }

        // --locked: the gate reads the lock file and never writes it.
        // --deny-warnings: an optional dependency no feature's code uses, or one
        // named only for its features, fails as an unused one does.
        let args = vec![
            String::from("shear"),
            String::from("--locked"),
            String::from("--deny-warnings"),
            self.workspace_root.clone(),
        ];

        // 1 is the tool's own "found something"; anything else non-zero is a
        // workspace it could not read, which means it measured nothing.
        match self.runner.run_streaming("cargo", &args)? {
            Some(0) => Ok(()),
            Some(FOUND) => Err(GateFailure::UnusedDependency),
            exit_code => Err(GateFailure::CouldNotRun { exit_code }),
        }
    }
}

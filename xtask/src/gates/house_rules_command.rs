// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::gates::gate_failure::GateFailure;
use crate::process::command_runner::CommandRunner;

const BINARY_PREFIX: &str = "cargo-";
const RULE_BROKEN: i32 = 2;

// A house-rules tool -- stern4rust, grout4rust, shuck4rust -- run as a cargo
// subcommand over packages of a manifest. All three state their verdict the
// same way: 0 clean, 2 a rule broken, and anything else non-zero the tool
// failing to run at all. Kept apart so a bad manifest cannot read as a clean
// codebase.
pub struct HouseRulesCommand<'a> {
    manifest_path: String,
    packages: Vec<String>,
    runner: &'a dyn CommandRunner,
    tool: &'static str,
}

impl<'a> HouseRulesCommand<'a> {
    pub fn new(
        runner: &'a dyn CommandRunner,
        tool: &'static str,
        manifest_path: String,
        packages: Vec<String>,
    ) -> Self {
        Self {
            manifest_path,
            packages,
            runner,
            tool,
        }
    }

    pub fn run(&self) -> Result<(), GateFailure> {
        let binary = format!("{BINARY_PREFIX}{}", self.tool);
        if !self.runner.is_available(&binary) {
            return Err(GateFailure::NotInstalled { binary });
        }
        let mut args = vec![
            String::from(self.tool),
            String::from("--manifest-path"),
            self.manifest_path.clone(),
        ];
        for package in &self.packages {
            args.push(String::from("--package"));
            args.push(package.clone());
        }
        match self.runner.run_streaming("cargo", &args)? {
            Some(0) => Ok(()),
            Some(RULE_BROKEN) => Err(GateFailure::RuleBroken),
            code => Err(GateFailure::CouldNotRun { exit_code: code }),
        }
    }
}

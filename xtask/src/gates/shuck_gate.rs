// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::gates::gate::Gate;
use crate::gates::gate_failure::GateFailure;
use crate::gates::house_rules_command::HouseRulesCommand;
use crate::process::command_runner::CommandRunner;

const TOOL: &str = "shuck4rust";

// shuck4rust's house rules: the tests of a workspace and their reach -- how each test
// is written, and what calls each public item.
pub struct ShuckGate<'a> {
    command: HouseRulesCommand<'a>,
}

impl<'a> ShuckGate<'a> {
    pub fn new(
        runner: &'a dyn CommandRunner,
        manifest_path: String,
        packages: Vec<String>,
    ) -> Self {
        Self {
            command: HouseRulesCommand::new(runner, TOOL, manifest_path, packages),
        }
    }
}

impl Gate for ShuckGate<'_> {
    fn label(&self) -> String {
        String::from("Test rules")
    }

    fn run(&self) -> Result<(), GateFailure> {
        self.command.run()
    }
}

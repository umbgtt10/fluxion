// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::gates::gate::Gate;
use crate::gates::gate_failure::GateFailure;
use crate::gates::house_rules_command::HouseRulesCommand;
use crate::process::command_runner::CommandRunner;

const TOOL: &str = "stern4rust";

// stern4rust's house rules: the shape and the style of a workspace -- its layout, its manifests, its
// headers and how its source reads.
pub struct SternGate<'a> {
    command: HouseRulesCommand<'a>,
}

impl<'a> SternGate<'a> {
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

impl Gate for SternGate<'_> {
    fn label(&self) -> String {
        String::from("House rules")
    }

    fn run(&self) -> Result<(), GateFailure> {
        self.command.run()
    }
}

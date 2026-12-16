// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::examples::example::Example;
use crate::gates::gate::Gate;
use crate::gates::gate_failure::GateFailure;
use crate::process::command_runner::CommandRunner;

pub struct ExampleGate<'a> {
    runner: &'a dyn CommandRunner,
    example: Example,
}

impl<'a> ExampleGate<'a> {
    pub fn new(runner: &'a dyn CommandRunner, example: Example) -> Self {
        Self { runner, example }
    }
}

impl Gate for ExampleGate<'_> {
    fn label(&self) -> String {
        format!("Example {}", self.example.name)
    }

    // Every program is looked for before the first step runs, so a missing
    // emulator is reported before a build that would be thrown away.
    fn run(&self) -> Result<(), GateFailure> {
        if let Some(step) = self
            .example
            .steps
            .iter()
            .find(|step| !self.runner.is_available(&step.program))
        {
            return Err(GateFailure::ProgramMissing {
                program: step.program.clone(),
            });
        }
        for step in &self.example.steps {
            let exit_code = self.runner.run_invocation(step)?;
            if exit_code != Some(0) {
                return Err(GateFailure::ExampleFailed {
                    example: self.example.name.clone(),
                    command: format!("{} {}", step.program, step.arguments.join(" ")),
                    exit_code,
                });
            }
        }
        Ok(())
    }
}

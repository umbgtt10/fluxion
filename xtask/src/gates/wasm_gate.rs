// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::gates::gate::Gate;
use crate::gates::gate_failure::GateFailure;
use crate::process::command_runner::CommandRunner;
use regex::Regex;

const BINARY: &str = "wasm-pack";
const ALL_PASSED: &str = r"test result: ok\. [1-9]\d* passed; 0 failed; 0 ignored";

// One crate's tests compiled to WASM and run under Node.js. Passing means the
// run succeeded and its summary says every test passed with none ignored, as
// the CI this replaces required -- and that some ran: a run of none passed
// that check while the crate's WASM tests were never compiled.
pub struct WasmGate<'a> {
    runner: &'a dyn CommandRunner,
    crate_dir: String,
    arguments: Vec<String>,
}

impl<'a> WasmGate<'a> {
    pub fn new(runner: &'a dyn CommandRunner, crate_dir: String, arguments: Vec<String>) -> Self {
        Self {
            runner,
            crate_dir,
            arguments,
        }
    }
}

impl Gate for WasmGate<'_> {
    fn label(&self) -> String {
        format!("WASM tests {}", self.crate_dir)
    }

    fn run(&self) -> Result<(), GateFailure> {
        if !self.runner.is_available(BINARY) {
            return Err(GateFailure::NotInstalled {
                binary: String::from(BINARY),
            });
        }
        let mut args = vec![
            String::from("test"),
            String::from("--node"),
            self.crate_dir.clone(),
        ];
        args.extend(self.arguments.iter().cloned());
        let outcome = self.runner.run_capturing(BINARY, &args)?;
        let output = format!("{}{}", outcome.stdout(), outcome.stderr());
        println!("{output}");
        let all_passed = Regex::new(ALL_PASSED).is_ok_and(|pattern| pattern.is_match(&output));
        if outcome.exit_code() == Some(0) && all_passed {
            return Ok(());
        }
        Err(GateFailure::TestsFailed {
            suite: format!("{} under WASM", self.crate_dir),
        })
    }
}

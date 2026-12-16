// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::process::command_outcome::CommandOutcome;
use crate::process::invocation::Invocation;
use crate::process::launch_failure::LaunchFailure;

pub trait CommandRunner {
    fn is_available(&self, binary_name: &str) -> bool;

    fn run_streaming(&self, program: &str, args: &[String]) -> Result<Option<i32>, LaunchFailure>;

    fn run_capturing(
        &self,
        program: &str,
        args: &[String],
    ) -> Result<CommandOutcome, LaunchFailure>;

    // Streams like `run_streaming`, from the invocation's directory. A program
    // still running at its time limit is killed and answers `None`.
    fn run_invocation(&self, invocation: &Invocation) -> Result<Option<i32>, LaunchFailure>;
}

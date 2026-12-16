// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandOutcome {
    exit_code: Option<i32>,
    stdout: String,
    stderr: String,
}

impl CommandOutcome {
    pub fn new(exit_code: Option<i32>, stdout: String, stderr: String) -> Self {
        Self {
            exit_code,
            stdout,
            stderr,
        }
    }

    pub fn exit_code(&self) -> Option<i32> {
        self.exit_code
    }

    // None means the process was killed by a signal rather than exiting, which
    // is a failure and not an unknown.
    pub fn is_success(&self) -> bool {
        self.exit_code == Some(0)
    }

    pub fn stderr(&self) -> &str {
        &self.stderr
    }

    pub fn stdout(&self) -> &str {
        &self.stdout
    }
}

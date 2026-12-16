// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::process::command_outcome::CommandOutcome;
use crate::process::command_runner::CommandRunner;
use crate::process::invocation::Invocation;
use crate::process::launch_failure::LaunchFailure;
use crate::process::ticker::Ticker;
use std::env::consts::EXE_SUFFIX;
use std::env::split_paths;
use std::env::var_os;
use std::io;
use std::path::PathBuf;
use std::process::Child;
use std::process::Command;
use std::time::Duration;

pub struct SystemCommandRunner {
    ticker: Box<dyn Ticker>,
}

impl SystemCommandRunner {
    pub fn new(ticker: Box<dyn Ticker>) -> Self {
        Self { ticker }
    }

    fn locate(binary_name: &str) -> Option<PathBuf> {
        let exe_name = format!("{binary_name}{EXE_SUFFIX}");
        let path_var = var_os("PATH")?;
        split_paths(&path_var)
            .map(|directory| directory.join(&exe_name))
            .find(|candidate| candidate.is_file())
    }

    // A time limit counts in ticks, one poll each, then a last look before the
    // kill.
    fn wait_within(&self, mut child: Child, limit: Duration) -> io::Result<Option<i32>> {
        let ticks = limit
            .as_millis()
            .div_ceil(self.ticker.period().as_millis().max(1));
        for _ in 0..ticks {
            if let Some(status) = child.try_wait()? {
                return Ok(status.code());
            }
            self.ticker.tick();
        }
        if let Some(status) = child.try_wait()? {
            return Ok(status.code());
        }
        child.kill()?;
        child.wait()?;
        Ok(None)
    }
}

impl CommandRunner for SystemCommandRunner {
    fn is_available(&self, binary_name: &str) -> bool {
        Self::locate(binary_name).is_some()
    }

    fn run_streaming(&self, program: &str, args: &[String]) -> Result<Option<i32>, LaunchFailure> {
        Command::new(program)
            .args(args)
            .status()
            .map(|status| status.code())
            .map_err(|error| LaunchFailure::new(program, &error.to_string()))
    }

    fn run_capturing(
        &self,
        program: &str,
        args: &[String],
    ) -> Result<CommandOutcome, LaunchFailure> {
        let output = Command::new(program)
            .args(args)
            .output()
            .map_err(|error| LaunchFailure::new(program, &error.to_string()))?;

        Ok(CommandOutcome::new(
            output.status.code(),
            String::from_utf8_lossy(&output.stdout).into_owned(),
            String::from_utf8_lossy(&output.stderr).into_owned(),
        ))
    }

    fn run_invocation(&self, invocation: &Invocation) -> Result<Option<i32>, LaunchFailure> {
        let launch_failure =
            |error: io::Error| LaunchFailure::new(&invocation.program, &error.to_string());
        let mut child = Command::new(&invocation.program)
            .args(&invocation.arguments)
            .current_dir(&invocation.directory)
            .spawn()
            .map_err(launch_failure)?;
        match invocation.time_limit {
            Some(limit) => self.wait_within(child, limit).map_err(launch_failure),
            None => child
                .wait()
                .map(|status| status.code())
                .map_err(launch_failure),
        }
    }
}

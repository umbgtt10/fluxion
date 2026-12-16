// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::examples::example::Example;
use crate::process::invocation::Invocation;
use std::path::PathBuf;
use std::time::Duration;

const HOST_EXAMPLES: [&str; 2] = ["stream-aggregation", "legacy-integration"];
const HOST_RUN_LIMIT: Duration = Duration::from_secs(120);
const SENSORS: &str = "embassy-sensors";
const SENSORS_TARGET: &str = "thumbv7em-none-eabihf";
// The demo runs for 30 seconds, then exits through semihosting.
const SENSORS_RUN_LIMIT: Duration = Duration::from_secs(60);
const DASHBOARD: &str = "wasm-dashboard";
const DASHBOARD_TARGET: &str = "wasm32-unknown-unknown";

pub struct ExampleCatalogue {
    root: PathBuf,
}

impl ExampleCatalogue {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn examples(&self) -> Vec<Example> {
        let mut examples: Vec<Example> = HOST_EXAMPLES
            .iter()
            .map(|name| self.host_example(name))
            .collect();
        examples.push(self.sensors());
        examples.push(self.dashboard());
        examples
    }

    fn cargo(&self, name: &str, arguments: &[&str], time_limit: Option<Duration>) -> Invocation {
        Invocation {
            directory: self.directory(name),
            program: String::from("cargo"),
            arguments: Self::words(arguments),
            time_limit,
        }
    }

    // A browser page: built for its target, with nothing here to run it in.
    fn dashboard(&self) -> Example {
        Example {
            name: String::from(DASHBOARD),
            steps: vec![self.cargo(
                DASHBOARD,
                &["build", "--release", "--target", DASHBOARD_TARGET],
                None,
            )],
        }
    }

    fn directory(&self, name: &str) -> PathBuf {
        self.root.join("examples").join(name)
    }

    fn host_example(&self, name: &str) -> Example {
        Example {
            name: String::from(name),
            steps: vec![
                self.cargo(name, &["build", "--release"], None),
                self.cargo(name, &["run", "--release"], Some(HOST_RUN_LIMIT)),
            ],
        }
    }

    // Built for the Cortex-M4F and run on QEMU's mps2-an386 board.
    fn sensors(&self) -> Example {
        let firmware = format!("target/{SENSORS_TARGET}/release/{SENSORS}");
        Example {
            name: String::from(SENSORS),
            steps: vec![
                self.cargo(
                    SENSORS,
                    &["build", "--release", "--target", SENSORS_TARGET],
                    None,
                ),
                Invocation {
                    directory: self.directory(SENSORS),
                    program: String::from("qemu-system-arm"),
                    arguments: Self::words(&[
                        "-cpu",
                        "cortex-m4",
                        "-machine",
                        "mps2-an386",
                        "-nographic",
                        "-semihosting-config",
                        "enable=on,target=native",
                        "-kernel",
                        &firmware,
                    ]),
                    time_limit: Some(SENSORS_RUN_LIMIT),
                },
            ],
        }
    }

    fn words(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| String::from(*word)).collect()
    }
}

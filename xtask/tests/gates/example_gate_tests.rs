// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::gates::support::fake_command_runner::FakeCommandRunner;
use std::path::PathBuf;
use std::time::Duration;
use xtask::examples::example::Example;
use xtask::gates::example_gate::ExampleGate;
use xtask::gates::gate::Gate;
use xtask::gates::gate_failure::GateFailure;
use xtask::process::invocation::Invocation;

fn example() -> Example {
    let directory = PathBuf::from("examples/embassy-sensors");
    Example {
        name: String::from("embassy-sensors"),
        steps: vec![
            Invocation {
                directory: directory.clone(),
                program: String::from("cargo"),
                arguments: vec![String::from("build"), String::from("--release")],
                time_limit: None,
            },
            Invocation {
                directory,
                program: String::from("qemu-system-arm"),
                arguments: vec![String::from("-kernel"), String::from("firmware")],
                time_limit: Some(Duration::from_secs(60)),
            },
        ],
    }
}

#[test]
fn label_names_the_example() {
    // Arrange
    let runner = FakeCommandRunner::new();

    // Act
    let label = ExampleGate::new(&runner, example()).label();

    // Assert
    assert_eq!(label, "Example embassy-sensors");
}

#[test]
fn run_with_a_failing_build_stops_before_running() {
    // Arrange
    let runner = FakeCommandRunner::new().with_invocation_codes(vec![Some(101)]);

    // Act
    let result = ExampleGate::new(&runner, example()).run();

    // Assert
    assert_eq!(
        result,
        Err(GateFailure::ExampleFailed {
            example: String::from("embassy-sensors"),
            command: String::from("cargo build --release"),
            exit_code: Some(101),
        })
    );
    assert_eq!(runner.invocations(), vec![example().steps[0].clone()]);
}

#[test]
fn run_with_a_missing_program_fails_before_running_anything() {
    // Arrange
    let runner = FakeCommandRunner::new().with_missing("qemu-system-arm");

    // Act
    let result = ExampleGate::new(&runner, example()).run();

    // Assert
    assert_eq!(
        result,
        Err(GateFailure::ProgramMissing {
            program: String::from("qemu-system-arm"),
        })
    );
    assert!(runner.invocations().is_empty());
}

#[test]
fn run_with_a_run_stopped_at_its_time_limit_fails() {
    // Arrange
    let runner = FakeCommandRunner::new().with_invocation_codes(vec![Some(0), None]);

    // Act
    let result = ExampleGate::new(&runner, example()).run();

    // Assert
    assert_eq!(
        result,
        Err(GateFailure::ExampleFailed {
            example: String::from("embassy-sensors"),
            command: String::from("qemu-system-arm -kernel firmware"),
            exit_code: None,
        })
    );
}

#[test]
fn run_with_every_step_passing_runs_each_step_in_order() {
    // Arrange
    let runner = FakeCommandRunner::new();

    // Act
    let result = ExampleGate::new(&runner, example()).run();

    // Assert
    assert!(result.is_ok());
    assert_eq!(runner.invocations(), example().steps);
}

// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::gates::support::fake_command_runner::FakeCommandRunner;
use xtask::gates::gate::Gate;
use xtask::gates::gate_failure::GateFailure;
use xtask::gates::shear_gate::ShearGate;

fn gate(runner: &FakeCommandRunner) -> ShearGate<'_> {
    ShearGate::new(runner, String::from("/repo"))
}

#[test]
fn label_names_the_unused_dependencies_gate() {
    // Arrange
    let runner = FakeCommandRunner::new();

    // Act
    let label = gate(&runner).label();

    // Assert
    assert_eq!(label, "Unused dependencies");
}

#[test]
fn run_checks_the_workspace_locked_with_warnings_denied() {
    // Arrange
    let runner = FakeCommandRunner::new();

    // Act
    let _ = gate(&runner).run();

    // Assert
    assert_eq!(
        runner.calls(),
        vec![vec![
            String::from("shear"),
            String::from("--locked"),
            String::from("--deny-warnings"),
            String::from("/repo"),
        ]]
    );
    assert_eq!(runner.programs(), vec![String::from("cargo")]);
}

#[test]
fn run_with_a_zero_exit_code_returns_ok() {
    // Arrange
    let runner = FakeCommandRunner::new().with_streaming_code(Some(0));

    // Act
    let result = gate(&runner).run();

    // Assert
    assert!(result.is_ok());
}

#[test]
fn run_with_exit_code_one_reports_an_unused_dependency() {
    // Arrange
    let runner = FakeCommandRunner::new().with_streaming_code(Some(1));

    // Act
    let result = gate(&runner).run();

    // Assert
    assert_eq!(result, Err(GateFailure::UnusedDependency));
}

#[test]
fn run_with_exit_code_two_reports_it_could_not_run() {
    // Arrange
    let runner = FakeCommandRunner::new().with_streaming_code(Some(2));

    // Act
    let result = gate(&runner).run();

    // Assert
    assert_eq!(result, Err(GateFailure::CouldNotRun { exit_code: Some(2) }));
}

#[test]
fn run_without_cargo_shear_reports_it_not_installed() {
    // Arrange
    let runner = FakeCommandRunner::new().with_available(false);

    // Act
    let result = gate(&runner).run();

    // Assert
    assert_eq!(
        result,
        Err(GateFailure::NotInstalled {
            binary: String::from("cargo-shear"),
        })
    );
}

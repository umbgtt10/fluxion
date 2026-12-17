// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

// A house-rules tool -- stern4rust, grout4rust or shuck4rust -- run as a cargo
// subcommand, its exit code read as all three state it.

use crate::gates::support::fake_command_runner::FakeCommandRunner;
use xtask::gates::house_rules_command::HouseRulesCommand;

fn command(runner: &FakeCommandRunner) -> HouseRulesCommand<'_> {
    HouseRulesCommand::new(
        runner,
        "shuck4rust",
        String::from("Cargo.toml"),
        vec![String::from("fluxion-core"), String::from("xtask")],
    )
}

#[test]
fn run_passes_the_manifest_path_and_every_package_to_the_tool() {
    // Arrange
    let runner = FakeCommandRunner::new();

    // Act
    let _ = command(&runner).run();

    // Assert
    assert_eq!(
        runner.calls(),
        vec![vec![
            String::from("shuck4rust"),
            String::from("--manifest-path"),
            String::from("Cargo.toml"),
            String::from("--package"),
            String::from("fluxion-core"),
            String::from("--package"),
            String::from("xtask"),
        ]]
    );
}

#[test]
fn run_with_a_zero_exit_code_returns_ok() {
    // Arrange
    let runner = FakeCommandRunner::new().with_streaming_code(Some(0));

    // Act
    let result = command(&runner).run();

    // Assert
    assert!(result.is_ok());
}

#[test]
fn run_with_exit_code_one_reports_a_failure_to_run() {
    // Arrange
    let runner = FakeCommandRunner::new().with_streaming_code(Some(1));

    // Act
    let result = command(&runner).run();

    // Assert
    assert!(result.is_err_and(|error| error.to_string().contains("could not run")));
}

// 2 is a rule broken and 1 is the tool failing to start. Collapsing them would
// let a bad manifest read as a clean codebase.
#[test]
fn run_with_exit_code_two_reports_a_broken_rule() {
    // Arrange
    let runner = FakeCommandRunner::new().with_streaming_code(Some(2));

    // Act
    let result = command(&runner).run();

    // Assert
    assert_eq!(
        result.map_err(|failure| failure.to_string()),
        Err(String::from("a house coding rule was broken"))
    );
}

#[test]
fn run_with_the_tool_missing_returns_an_install_hint() {
    // Arrange
    let runner = FakeCommandRunner::new().with_available(false);

    // Act
    let result = command(&runner).run();

    // Assert
    assert!(
        result.is_err_and(|error| error.to_string().contains("cargo install cargo-shuck4rust"))
    );
}

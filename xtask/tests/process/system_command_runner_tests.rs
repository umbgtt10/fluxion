// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

#[cfg(unix)]
use crate::process::support::no_wait_ticker::NoWaitTicker;
use std::env::current_dir;
use std::path::PathBuf;
use std::time::Duration;
use xtask::process::command_runner::CommandRunner;
use xtask::process::invocation::Invocation;
use xtask::process::system_command_runner::SystemCommandRunner;
use xtask::process::system_ticker::SystemTicker;

fn runner() -> SystemCommandRunner {
    SystemCommandRunner::new(Box::new(SystemTicker::new(Duration::from_millis(100))))
}

#[test]
fn is_available_for_a_binary_on_the_path_returns_true() {
    // Arrange
    let runner = runner();

    // Act
    let available = runner.is_available("cargo");

    // Assert
    assert!(available, "cargo runs this test, so it is on the PATH");
}

#[test]
fn is_available_for_a_binary_that_does_not_exist_returns_false() {
    // Arrange
    let runner = runner();

    // Act
    let available = runner.is_available("cargo-no-such-subcommand-4rust");

    // Assert
    assert!(!available);
}

#[test]
fn run_capturing_a_program_that_does_not_exist_returns_a_launch_error() {
    // Arrange
    let runner = runner();

    // Act
    let result = runner.run_capturing("no-such-program-4rust", &[]);

    // Assert
    assert!(
        result.is_err_and(|error| error.to_string().starts_with("failed to launch")),
        "a missing program is a launch failure, not an exit code"
    );
}

#[test]
fn run_capturing_a_succeeding_command_returns_its_stdout_and_zero() {
    // Arrange
    let runner = runner();
    let args = vec![String::from("--version")];

    // Act
    let outcome = runner.run_capturing("cargo", &args).expect("cargo runs");

    // Assert
    assert_eq!(outcome.exit_code(), Some(0));
    assert!(outcome.stdout().starts_with("cargo "));
}

#[test]
fn run_invocation_a_succeeding_command_returns_zero() {
    // Arrange
    let runner = runner();
    let invocation = Invocation {
        directory: current_dir().expect("the tests run in a directory"),
        program: String::from("cargo"),
        arguments: vec![String::from("--version")],
        time_limit: Some(Duration::from_secs(60)),
    };

    // Act
    let code = runner.run_invocation(&invocation).expect("cargo runs");

    // Assert
    assert_eq!(code, Some(0));
}

#[test]
fn run_invocation_in_a_directory_that_does_not_exist_returns_a_launch_error() {
    // Arrange
    let runner = runner();
    let invocation = Invocation {
        directory: PathBuf::from("no-such-directory-4rust"),
        program: String::from("cargo"),
        arguments: vec![String::from("--version")],
        time_limit: None,
    };

    // Act
    let result = runner.run_invocation(&invocation);

    // Assert
    assert!(
        result.is_err_and(|error| error.to_string().starts_with("failed to launch cargo")),
        "a missing directory is a launch failure, not an exit code"
    );
}

#[cfg(unix)]
#[test]
fn run_invocation_past_its_time_limit_stops_the_program_and_returns_none() {
    // Arrange
    let ticker = NoWaitTicker::new(Duration::from_millis(100));
    let invocation = Invocation {
        directory: current_dir().expect("the tests run in a directory"),
        program: String::from("sleep"),
        arguments: vec![String::from("30")],
        time_limit: Some(Duration::from_millis(200)),
    };

    // Act
    let code = SystemCommandRunner::new(Box::new(ticker))
        .run_invocation(&invocation)
        .expect("sleep runs");

    // Assert
    assert_eq!(code, None);
}

#[test]
fn run_streaming_a_succeeding_command_returns_zero() {
    // Arrange
    let runner = runner();
    let args = vec![String::from("--version")];

    // Act
    let code = runner.run_streaming("cargo", &args).expect("cargo runs");

    // Assert
    assert_eq!(code, Some(0));
}

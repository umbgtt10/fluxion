// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::gates::support::fake_command_runner::FakeCommandRunner;
use xtask::gates::gate::Gate;
use xtask::gates::gate_failure::GateFailure;
use xtask::gates::wasm_gate::WasmGate;

const PASSED: &str = "running 12 tests\ntest result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n";

fn gate(runner: &FakeCommandRunner) -> WasmGate<'_> {
    WasmGate::new(
        runner,
        String::from("fluxion-core"),
        vec![String::from("--no-default-features")],
    )
}

#[test]
fn label_names_the_crate_under_wasm() {
    // Arrange
    let runner = FakeCommandRunner::new();

    // Act
    let label = gate(&runner).label();

    // Assert
    assert_eq!(label, "WASM tests fluxion-core");
}

#[test]
fn run_tests_the_crate_under_node_with_its_arguments() {
    // Arrange
    let runner = FakeCommandRunner::new()
        .with_streaming_code(Some(0))
        .with_stdout(PASSED);

    // Act
    let result = gate(&runner).run();

    // Assert
    assert!(result.is_ok());
    assert_eq!(
        runner.calls(),
        vec![vec![
            String::from("test"),
            String::from("--node"),
            String::from("fluxion-core"),
            String::from("--no-default-features"),
        ]]
    );
    assert_eq!(runner.programs(), vec![String::from("wasm-pack")]);
}

#[test]
fn run_with_a_failing_exit_code_fails_whatever_it_printed() {
    // Arrange
    let runner = FakeCommandRunner::new()
        .with_streaming_code(Some(1))
        .with_stdout(PASSED);

    // Act
    let result = gate(&runner).run();

    // Assert
    assert_eq!(
        result,
        Err(GateFailure::TestsFailed {
            suite: String::from("fluxion-core under WASM"),
        })
    );
}

#[test]
fn run_with_an_ignored_test_fails() {
    // Arrange
    let runner = FakeCommandRunner::new()
        .with_streaming_code(Some(0))
        .with_stdout("test result: ok. 11 passed; 0 failed; 1 ignored; 0 measured\n");

    // Act
    let result = gate(&runner).run();

    // Assert
    assert_eq!(
        result,
        Err(GateFailure::TestsFailed {
            suite: String::from("fluxion-core under WASM"),
        })
    );
}

#[test]
fn run_with_no_test_run_fails() {
    // Arrange
    let runner = FakeCommandRunner::new()
        .with_streaming_code(Some(0))
        .with_stdout("test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured\n");

    // Act
    let result = gate(&runner).run();

    // Assert
    assert_eq!(
        result,
        Err(GateFailure::TestsFailed {
            suite: String::from("fluxion-core under WASM"),
        })
    );
}

#[test]
fn run_without_wasm_pack_reports_it_not_installed() {
    // Arrange
    let runner = FakeCommandRunner::new().with_available(false);

    // Act
    let result = gate(&runner).run();

    // Assert
    assert_eq!(
        result,
        Err(GateFailure::NotInstalled {
            binary: String::from("wasm-pack"),
        })
    );
}

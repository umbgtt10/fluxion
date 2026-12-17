// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::gates::support::fake_command_runner::FakeCommandRunner;
use xtask::crap::crap_report_parser::CrapReportParser;
use xtask::gates::crap_sweep::CrapSweep;
use xtask::gates::gate::Gate;

const CLEAN_REPORT: &str = r#"{
  "total_functions": 2,
  "crappy_functions": 0,
  "crappy_percent": 0.0,
  "functions": []
}"#;

fn packages() -> Vec<String> {
    ["fluxion-core", "fluxion-stream", "fluxion-exec"]
        .iter()
        .map(|package| String::from(*package))
        .collect()
}

#[test]
fn gates_of_no_packages_are_none() {
    // Arrange
    let runner = FakeCommandRunner::new();
    let parser = CrapReportParser::new();
    let sweep = CrapSweep::new(
        &runner,
        &parser,
        String::from("Cargo.toml"),
        String::from("15"),
    );

    // Act
    let gates = sweep.gates(&[]);

    // Assert
    assert!(gates.is_empty());
}

#[test]
fn gates_of_three_packages_keep_the_threshold_and_the_manifest() {
    // Arrange
    let runner = FakeCommandRunner::new().with_stdout(CLEAN_REPORT);
    let parser = CrapReportParser::new();
    let sweep = CrapSweep::new(
        &runner,
        &parser,
        String::from("core/Cargo.toml"),
        String::from("15"),
    );

    // Act
    let gates = sweep.gates(&packages());

    // Assert
    for gate in &gates {
        gate.run().expect("a clean report");
    }
    let calls = runner.calls();
    assert_eq!(calls.len(), 3);
    assert!(calls.iter().all(|call| {
        call.windows(2)
            .any(|pair| pair[0] == "--threshold" && pair[1] == "15")
            && call
                .windows(2)
                .any(|pair| pair[0] == "--manifest-path" && pair[1] == "core/Cargo.toml")
    }));
}

// crap4rust names the report it writes after every package it measures,
// joined: one call a package keeps that name within what a filesystem takes.
#[test]
fn gates_of_three_packages_measure_one_package_each_in_the_order_given() {
    // Arrange
    let runner = FakeCommandRunner::new().with_stdout(CLEAN_REPORT);
    let parser = CrapReportParser::new();
    let sweep = CrapSweep::new(
        &runner,
        &parser,
        String::from("Cargo.toml"),
        String::from("15"),
    );

    // Act
    let gates = sweep.gates(&packages());

    // Assert
    for gate in &gates {
        gate.run().expect("a clean report");
    }
    let measured: Vec<Vec<String>> = runner
        .calls()
        .iter()
        .map(|call| {
            call.windows(2)
                .filter(|pair| pair[0] == "--package")
                .map(|pair| pair[1].clone())
                .collect()
        })
        .collect();
    assert_eq!(
        measured,
        vec![
            vec![String::from("fluxion-core")],
            vec![String::from("fluxion-stream")],
            vec![String::from("fluxion-exec")],
        ]
    );
}

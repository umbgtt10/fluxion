// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::feature_gating::fake_doc_pages::FakeDocPages;
use crate::gates::support::fake_command_runner::FakeCommandRunner;
use xtask::feature_gating::compilation::Compilation;
use xtask::feature_gating::feature_check::FeatureCheck;
use xtask::feature_gating::feature_gating_gate::FeatureGatingGate;
use xtask::gates::gate::Gate;
use xtask::gates::gate_failure::GateFailure;

fn check(expected: &str, unexpected: &str) -> FeatureCheck {
    FeatureCheck {
        package: String::from("fluxion-stream"),
        features: String::from("runtime-embassy"),
        expected: vec![String::from(expected)],
        unexpected: vec![String::from(unexpected)],
    }
}

#[test]
fn label_names_the_feature_gating_gate() {
    // Arrange
    let runner = FakeCommandRunner::new();
    let pages = FakeDocPages::new(Vec::new());
    let gate = FeatureGatingGate::new(
        &runner,
        &pages,
        String::from("Cargo.toml"),
        Vec::new(),
        Vec::new(),
    );

    // Act
    let label = gate.label();

    // Assert
    assert_eq!(label, "Feature gating");
}

#[test]
fn run_checks_each_compilation_without_default_features() {
    // Arrange
    let runner = FakeCommandRunner::new().with_streaming_code(Some(0));
    let pages = FakeDocPages::new(Vec::new());
    let gate = FeatureGatingGate::new(
        &runner,
        &pages,
        String::from("Cargo.toml"),
        vec![Compilation {
            package: String::from("fluxion-stream"),
            features: String::from("runtime-smol"),
        }],
        Vec::new(),
    );

    // Act
    let result = gate.run();

    // Assert
    assert!(result.is_ok());
    assert_eq!(
        runner.calls(),
        vec![vec![
            String::from("check"),
            String::from("--manifest-path"),
            String::from("Cargo.toml"),
            String::from("--package"),
            String::from("fluxion-stream"),
            String::from("--quiet"),
            String::from("--no-default-features"),
            String::from("--features"),
            String::from("runtime-smol"),
        ]]
    );
}

#[test]
fn run_with_a_compilation_failing_counts_it() {
    // Arrange
    let runner = FakeCommandRunner::new().with_streaming_code(Some(101));
    let pages = FakeDocPages::new(Vec::new());
    let gate = FeatureGatingGate::new(
        &runner,
        &pages,
        String::from("Cargo.toml"),
        vec![Compilation {
            package: String::from("fluxion-stream"),
            features: String::from("runtime-smol"),
        }],
        Vec::new(),
    );

    // Act
    let result = gate.run();

    // Assert
    assert_eq!(
        result,
        Err(GateFailure::FeatureGatingBroken { failures: 1 })
    );
}

#[test]
fn run_with_a_missing_and_an_unwanted_symbol_counts_both() {
    // Arrange
    let runner = FakeCommandRunner::new().with_streaming_code(Some(0));
    let pages = FakeDocPages::new(vec![String::from("href=\"trait.ShareExt.html\"")]);
    let gate = FeatureGatingGate::new(
        &runner,
        &pages,
        String::from("Cargo.toml"),
        Vec::new(),
        vec![check("TapExt", "ShareExt")],
    );

    // Act
    let result = gate.run();

    // Assert
    assert_eq!(
        result,
        Err(GateFailure::FeatureGatingBroken { failures: 2 })
    );
}

#[test]
fn run_with_a_symbol_present_and_one_absent_as_expected_passes() {
    // Arrange
    let runner = FakeCommandRunner::new().with_streaming_code(Some(0));
    let pages = FakeDocPages::new(vec![String::from("href=\"trait.TapExt.html\"")]);
    let gate = FeatureGatingGate::new(
        &runner,
        &pages,
        String::from("Cargo.toml"),
        Vec::new(),
        vec![check("TapExt", "ShareExt")],
    );

    // Act
    let result = gate.run();

    // Assert
    assert!(result.is_ok());
    assert_eq!(pages.cleared(), vec![String::from("fluxion_stream")]);
}

#[test]
fn run_without_generated_docs_counts_the_check() {
    // Arrange
    let runner = FakeCommandRunner::new().with_streaming_code(Some(0));
    let pages = FakeDocPages::missing();
    let gate = FeatureGatingGate::new(
        &runner,
        &pages,
        String::from("Cargo.toml"),
        Vec::new(),
        vec![check("TapExt", "ShareExt")],
    );

    // Act
    let result = gate.run();

    // Assert
    assert_eq!(
        result,
        Err(GateFailure::FeatureGatingBroken { failures: 1 })
    );
}

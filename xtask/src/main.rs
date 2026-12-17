// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use std::env::args;
use std::path::Path;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;
use xtask::crap::crap_report_parser::CrapReportParser;
use xtask::examples::example_catalogue::ExampleCatalogue;
use xtask::feature_gating::disk_doc_pages::DiskDocPages;
use xtask::feature_gating::feature_checks::FeatureChecks;
use xtask::feature_gating::feature_gating_gate::FeatureGatingGate;
use xtask::gates::crap_sweep::CrapSweep;
use xtask::gates::deny_gate::DenyGate;
use xtask::gates::dry_gate::DryGate;
use xtask::gates::example_gate::ExampleGate;
use xtask::gates::gate::Gate;
use xtask::gates::grout_gate::GroutGate;
use xtask::gates::iceberg_gate::IcebergGate;
use xtask::gates::shear_gate::ShearGate;
use xtask::gates::shuck_gate::ShuckGate;
use xtask::gates::stage2::Stage2;
use xtask::gates::stern_gate::SternGate;
use xtask::gates::twin_gate::TwinGate;
use xtask::gates::wasm_gate::WasmGate;
use xtask::process::system_command_runner::SystemCommandRunner;
use xtask::process::system_ticker::SystemTicker;

const XTASK_PACKAGE: &str = "xtask";
const LIBRARY_PACKAGES: [&str; 3] = ["fluxion-core", "fluxion-rx", "fluxion-test-utils"];
// The packages whose every source file has a mirrored test file, the only ones
// twin4rust can hold today: xtask, since the consolidation left no library
// crate whole. The library crates join as their tests are mirrored
// (docs/history/PLAN-0.9.0.md, S7), and the list only grows.
const MIRRORED_PACKAGES: [&str; 1] = [XTASK_PACKAGE];
const CRAP_THRESHOLD: &str = "30";
const ICEBERG_THRESHOLD: &str = "20";
const DRY_EXCLUDED: [&str; 4] = ["target", "xtask", "benches", "examples"];
const DRY_BASELINE: &str = "dry4rust-baseline.json";
const DRY_MIN_NODES: &str = "25";
const POLL_PERIOD: Duration = Duration::from_millis(100);
const USAGE: &str = "usage: cargo xtask <stage2|examples|feature-gating|wasm>";

fn main() -> ExitCode {
    match args().nth(1).as_deref() {
        Some("stage2") => run_stage2(),
        Some("examples") => run_examples(),
        Some("feature-gating") => run_feature_gating(),
        Some("wasm") => run_wasm(),
        _ => {
            eprintln!("{USAGE}");
            ExitCode::FAILURE
        }
    }
}

fn run_stage2() -> ExitCode {
    let manifest_path = workspace_manifest_path();
    let runner = system_runner();
    let parser = CrapReportParser::new();

    // The examples first: they run the code, and fixing one changes what every
    // gate after them measures.
    let examples = example_gates(&runner);

    // The house rules reach xtask as well, so the crate that runs the gates is
    // held to them too: stern4rust's shape and style first -- its corrections
    // are renames and moves -- then grout4rust's design and shuck4rust's tests.
    let library: Vec<String> = LIBRARY_PACKAGES
        .iter()
        .map(|package| String::from(*package))
        .collect();
    let packages: Vec<String> = library
        .iter()
        .cloned()
        .chain([String::from(XTASK_PACKAGE)])
        .collect();
    let stern = SternGate::new(&runner, manifest_path.clone(), packages.clone());
    let grout = GroutGate::new(&runner, manifest_path.clone(), packages.clone());
    let shuck = ShuckGate::new(&runner, manifest_path.clone(), packages);

    // Then duplication, for the same reason: removing a duplicate moves code
    // between files, which changes what the gates behind it measure. Every
    // library crate at once, so a copy between two crates is seen.
    let root = workspace_root();
    let dry = DryGate::new(
        &runner,
        root.to_string_lossy().into_owned(),
        DRY_EXCLUDED
            .iter()
            .map(|path| String::from(*path))
            .collect(),
        root.join(DRY_BASELINE).to_string_lossy().into_owned(),
        String::from(DRY_MIN_NODES),
    );

    let crap = CrapSweep::new(
        &runner,
        &parser,
        manifest_path.clone(),
        String::from(CRAP_THRESHOLD),
    )
    .gates(&library);
    let mirrored: Vec<String> = MIRRORED_PACKAGES
        .iter()
        .map(|package| String::from(*package))
        .collect();
    let twin = TwinGate::new(&runner, manifest_path.clone(), mirrored);
    let iceberg = IcebergGate::new(
        &runner,
        manifest_path,
        library,
        String::from(ICEBERG_THRESHOLD),
    );
    let shear = ShearGate::new(&runner, root.to_string_lossy().into_owned());
    // Last: its advisories change without the code changing (see DenyGate).
    let deny = DenyGate::new(&runner, workspace_manifest_path());

    let mut gates: Vec<&dyn Gate> = examples.iter().map(|gate| gate as &dyn Gate).collect();
    gates.extend([&stern as &dyn Gate, &grout, &shuck, &dry]);
    gates.extend(crap.iter().map(|gate| gate as &dyn Gate));
    gates.extend([&twin as &dyn Gate, &iceberg, &shear, &deny]);

    match Stage2::new(gates).run() {
        Ok(()) => {
            println!("\nfluxion Stage 2 passed!");
            ExitCode::SUCCESS
        }
        Err(reason) => {
            eprintln!("\nFailed: {reason}");
            ExitCode::FAILURE
        }
    }
}

// Each runtime feature held to what it exposes, as stage 1 asks.
fn run_examples() -> ExitCode {
    let runner = system_runner();
    let examples = example_gates(&runner);
    match Stage2::new(examples.iter().map(|gate| gate as &dyn Gate).collect()).run() {
        Ok(()) => {
            println!("\nEvery fluxion example ran.");
            ExitCode::SUCCESS
        }
        Err(reason) => {
            eprintln!("\nFailed: {reason}");
            ExitCode::FAILURE
        }
    }
}

fn example_gates(runner: &SystemCommandRunner) -> Vec<ExampleGate<'_>> {
    ExampleCatalogue::new(workspace_root())
        .examples()
        .into_iter()
        .map(|example| ExampleGate::new(runner, example))
        .collect()
}

fn run_feature_gating() -> ExitCode {
    let runner = system_runner();
    let pages = DiskDocPages::new(workspace_root().join("target").join("doc"));
    let checks = FeatureChecks::new();
    let gate = FeatureGatingGate::new(
        &runner,
        &pages,
        workspace_manifest_path(),
        checks.compilations(),
        checks.symbols(),
    );
    match gate.run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            eprintln!("\nFailed: Feature gating -- {failure}");
            ExitCode::FAILURE
        }
    }
}

// fluxion-rx compiled to WASM with its WASM runtime, its tests under Node.js;
// fluxion-core compiles with it, and has no WASM tests of its own. cargo's
// options follow the crate's path; after `--` they would reach the test binary.
// The library's tests and the integration tests (`--lib --test all_tests`;
// wasm-pack's build step adds `--tests` itself), as before wasm-pack 0.15 ran
// doc tests too: those use tokio, and run natively in stage 1. fluxion-rx's WASM
// tests compile only with runtime-tokio off: with the default features on, as
// the script this replaces left them, none ran and the run passed. Its README
// examples, test targets of their own, use tokio: all_tests alone runs here.
fn run_wasm() -> ExitCode {
    let runner = system_runner();
    let root = workspace_root();
    let rx = WasmGate::new(
        &runner,
        root.join("fluxion").to_string_lossy().into_owned(),
        vec![
            String::from("--no-default-features"),
            String::from("--features"),
            String::from("runtime-wasm"),
            String::from("--lib"),
            String::from("--test"),
            String::from("all_tests"),
        ],
    );
    match Stage2::new(vec![&rx]).run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            eprintln!("\nFailed: {reason}");
            ExitCode::FAILURE
        }
    }
}

fn system_runner() -> SystemCommandRunner {
    SystemCommandRunner::new(Box::new(SystemTicker::new(POLL_PERIOD)))
}

fn workspace_manifest_path() -> String {
    workspace_root()
        .join("Cargo.toml")
        .to_string_lossy()
        .into_owned()
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives one directory below the workspace root")
        .to_path_buf()
}

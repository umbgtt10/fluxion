// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use std::env::args;
use std::fs::read_to_string;
use std::fs::write;
use std::path::Path;
use std::path::PathBuf;
use std::process::ExitCode;
use xtask::crap::crap_report_parser::CrapReportParser;
use xtask::feature_gating::disk_doc_pages::DiskDocPages;
use xtask::feature_gating::feature_checks::FeatureChecks;
use xtask::feature_gating::feature_gating_gate::FeatureGatingGate;
use xtask::gates::crap_sweep::CrapSweep;
use xtask::gates::deny_gate::DenyGate;
use xtask::gates::dry_gate::DryGate;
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
use xtask::readme::readme_failure::ReadmeFailure;
use xtask::readme::readme_inputs::ReadmeInputs;

const XTASK_PACKAGE: &str = "xtask";
const LIBRARY_PACKAGES: [&str; 8] = [
    "fluxion-core",
    "fluxion-exec",
    "fluxion-ordered-merge",
    "fluxion-runtime",
    "fluxion-rx",
    "fluxion-stream",
    "fluxion-stream-time",
    "fluxion-test-utils",
];
// The crates whose every source file has a mirrored test file, the only ones
// twin4rust can hold today: the others join as their tests are mirrored
// (docs/PLAN-0.9.0.md, S7), and the list only grows.
const MIRRORED_PACKAGES: [&str; 2] = ["fluxion-ordered-merge", "fluxion-rx"];
// fluxion-rx re-exports and defines no function: crap4rust has nothing to
// measure there until the consolidation makes it the library (S6).
const UNMEASURED_PACKAGE: &str = "fluxion-rx";
const CRAP_THRESHOLD: &str = "30";
const ICEBERG_THRESHOLD: &str = "20";
const DRY_EXCLUDED: [&str; 4] = ["target", "xtask", "benches", "examples"];
const DRY_BASELINE: &str = "dry4rust-baseline.json";
const DRY_MIN_NODES: &str = "25";
const README: &str = "README.md";
const README_EXAMPLES: [&str; 3] = [
    "fluxion/tests/example1_functional.rs",
    "fluxion/tests/example2_composition.rs",
    "fluxion/tests/example3_merge_with.rs",
];
const README_SECTIONS: [(&str, &str); 2] = [
    (
        "**Sequential Processing:**",
        "fluxion-exec/tests/subscribe_example.rs",
    ),
    (
        "**Latest-Value Processing (with auto-cancellation):**",
        "fluxion-exec/tests/subscribe_latest_example.rs",
    ),
];
const USAGE: &str = "usage: cargo xtask <stage2|feature-gating|wasm|readme [--check]>";

fn main() -> ExitCode {
    match args().nth(1).as_deref() {
        Some("stage2") => run_stage2(),
        Some("feature-gating") => run_feature_gating(),
        Some("wasm") => run_wasm(),
        Some("readme") => run_readme(args().nth(2).as_deref() == Some("--check")),
        _ => {
            eprintln!("{USAGE}");
            ExitCode::FAILURE
        }
    }
}

fn run_stage2() -> ExitCode {
    let manifest_path = workspace_manifest_path();
    let runner = SystemCommandRunner::new();
    let parser = CrapReportParser::new();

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

    let measured: Vec<String> = library
        .iter()
        .filter(|package| package.as_str() != UNMEASURED_PACKAGE)
        .cloned()
        .collect();
    let crap = CrapSweep::new(
        &runner,
        &parser,
        manifest_path.clone(),
        String::from(CRAP_THRESHOLD),
    )
    .gates(&measured);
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

    let mut gates: Vec<&dyn Gate> = vec![&stern, &grout, &shuck, &dry];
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
fn run_feature_gating() -> ExitCode {
    let runner = SystemCommandRunner::new();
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

// The crates that run in a browser, their tests under Node.js: fluxion-core
// with no runtime at all, fluxion-stream-time with the WASM runtime. cargo's
// options follow the crate's path; after `--` they would reach the test binary.
// The library's tests and the integration tests (`--lib --test *`; wasm-pack's
// build step adds `--tests` itself), as before wasm-pack 0.15 ran doc tests
// too: those use tokio, and run natively in stage 1. fluxion-stream-time's
// WASM tests compile only with runtime-tokio off: with its default features on,
// as the script this replaces left them, none ran and the run passed.
fn run_wasm() -> ExitCode {
    let runner = SystemCommandRunner::new();
    let root = workspace_root();
    let core = WasmGate::new(
        &runner,
        root.join("fluxion-core").to_string_lossy().into_owned(),
        vec![
            String::from("--no-default-features"),
            String::from("--lib"),
            String::from("--test"),
            String::from("*"),
        ],
    );
    let stream_time = WasmGate::new(
        &runner,
        root.join("fluxion-stream-time")
            .to_string_lossy()
            .into_owned(),
        vec![
            String::from("--no-default-features"),
            String::from("--features"),
            String::from("runtime-wasm"),
            String::from("--lib"),
            String::from("--test"),
            String::from("*"),
        ],
    );
    match Stage2::new(vec![&core, &stream_time]).run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            eprintln!("\nFailed: {reason}");
            ExitCode::FAILURE
        }
    }
}

// The README's examples, taken from the files they are tested in: written in
// place, or, with --check, compared and refused if they differ.
fn run_readme(check: bool) -> ExitCode {
    match readme(check) {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            eprintln!("{failure}");
            ExitCode::FAILURE
        }
    }
}

fn readme(check: bool) -> Result<(), ReadmeFailure> {
    let root = workspace_root();
    let read = |relative: &str| {
        let path = root.join(relative);
        read_to_string(&path).map_err(|error| ReadmeFailure::Unreadable {
            path: path.to_string_lossy().into_owned(),
            reason: error.to_string(),
        })
    };
    let examples = [
        read(README_EXAMPLES[0])?,
        read(README_EXAMPLES[1])?,
        read(README_EXAMPLES[2])?,
    ];
    let sections = README_SECTIONS
        .iter()
        .filter_map(|(marker, path)| read(path).ok().map(|text| (String::from(*marker), text)))
        .collect();
    let current = read(README)?;
    let synced = ReadmeInputs::new(read("Cargo.toml")?, examples, sections)
        .sync()
        .synced(&current)?;
    if check {
        return if synced == current {
            Ok(())
        } else {
            Err(ReadmeFailure::OutOfSync)
        };
    }
    write(root.join(README), synced).map_err(|error| ReadmeFailure::Unreadable {
        path: String::from(README),
        reason: error.to_string(),
    })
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

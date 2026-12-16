// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use std::path::PathBuf;
use std::time::Duration;
use xtask::examples::example::Example;
use xtask::examples::example_catalogue::ExampleCatalogue;
use xtask::process::invocation::Invocation;

fn arguments(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| String::from(*word)).collect()
}

fn examples() -> Vec<Example> {
    ExampleCatalogue::new(PathBuf::from("/workspace")).examples()
}

fn named(name: &str) -> Example {
    examples()
        .into_iter()
        .find(|example| example.name == name)
        .expect("the catalogue names the example")
}

#[test]
fn examples_build_each_example_in_its_own_directory() {
    // Arrange & Act
    let examples = examples();

    // Assert
    for example in examples {
        let directory = PathBuf::from("/workspace")
            .join("examples")
            .join(&example.name);
        assert!(
            example.steps.iter().all(|step| step.directory == directory),
            "{} runs outside {}",
            example.name,
            directory.display()
        );
    }
}

#[test]
fn examples_build_the_wasm_dashboard_for_wasm32_without_running_it() {
    // Arrange & Act
    let dashboard = named("wasm-dashboard");

    // Assert
    assert_eq!(
        dashboard.steps,
        vec![Invocation {
            directory: PathBuf::from("/workspace/examples/wasm-dashboard"),
            program: String::from("cargo"),
            arguments: arguments(&["build", "--release", "--target", "wasm32-unknown-unknown"]),
            time_limit: None,
        }]
    );
}

#[test]
fn examples_lists_the_four_examples_in_order() {
    // Arrange & Act
    let names: Vec<String> = examples().into_iter().map(|example| example.name).collect();

    // Assert
    assert_eq!(
        names,
        arguments(&[
            "stream-aggregation",
            "legacy-integration",
            "embassy-sensors",
            "wasm-dashboard",
        ])
    );
}

#[test]
fn examples_run_embassy_sensors_under_qemu_within_a_minute() {
    // Arrange & Act
    let sensors = named("embassy-sensors");

    // Assert
    let directory = PathBuf::from("/workspace/examples/embassy-sensors");
    assert_eq!(
        sensors.steps,
        vec![
            Invocation {
                directory: directory.clone(),
                program: String::from("cargo"),
                arguments: arguments(&["build", "--release", "--target", "thumbv7em-none-eabihf"]),
                time_limit: None,
            },
            Invocation {
                directory,
                program: String::from("qemu-system-arm"),
                arguments: arguments(&[
                    "-cpu",
                    "cortex-m4",
                    "-machine",
                    "mps2-an386",
                    "-nographic",
                    "-semihosting-config",
                    "enable=on,target=native",
                    "-kernel",
                    "target/thumbv7em-none-eabihf/release/embassy-sensors",
                ]),
                time_limit: Some(Duration::from_secs(60)),
            },
        ]
    );
}

#[test]
fn examples_run_the_host_examples_after_building_them() {
    // Arrange & Act
    let host = [named("stream-aggregation"), named("legacy-integration")];

    // Assert
    for example in host {
        let directory = PathBuf::from("/workspace/examples").join(&example.name);
        assert_eq!(
            example.steps,
            vec![
                Invocation {
                    directory: directory.clone(),
                    program: String::from("cargo"),
                    arguments: arguments(&["build", "--release"]),
                    time_limit: None,
                },
                Invocation {
                    directory,
                    program: String::from("cargo"),
                    arguments: arguments(&["run", "--release"]),
                    time_limit: Some(Duration::from_secs(120)),
                },
            ]
        );
    }
}

// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use xtask::feature_gating::compilation::Compilation;
use xtask::feature_gating::feature_checks::FeatureChecks;

#[test]
fn compilations_build_fluxion_rx_under_each_runtime() {
    // Arrange
    let checks = FeatureChecks::new();

    // Act
    let compilations = checks.compilations();

    // Assert
    assert_eq!(
        compilations,
        vec![
            Compilation {
                package: String::from("fluxion-rx"),
                features: String::from("runtime-tokio"),
            },
            Compilation {
                package: String::from("fluxion-rx"),
                features: String::from("runtime-smol"),
            },
            Compilation {
                package: String::from("fluxion-rx"),
                features: String::from("runtime-async-std"),
            },
            Compilation {
                package: String::from("fluxion-rx"),
                features: String::from("runtime-embassy"),
            },
            Compilation {
                package: String::from("fluxion-rx"),
                features: String::from("runtime-wasm"),
            },
        ]
    );
}

#[test]
fn symbols_holds_eleven_checks_and_embassy_excludes_what_spawns() {
    // Arrange
    let checks = FeatureChecks::new();

    // Act
    let symbols = checks.symbols();

    // Assert
    assert_eq!(symbols.len(), 11);
    let embassy_stream = symbols
        .iter()
        .find(|check| check.package == "fluxion-rx" && check.features == "runtime-embassy");
    assert_eq!(
        embassy_stream.map(|check| check.unexpected.clone()),
        Some(vec![
            String::from("PartitionExt"),
            String::from("ShareExt"),
            String::from("FluxionShared"),
            String::from("PartitionedStream"),
        ])
    );
}

// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use xtask::readme::workspace_versions::WorkspaceVersions;

const TOML: &str = "[workspace.package]\nversion = \"0.8.0\"\n\n[workspace.dependencies]\ntokio = { version = \"1.49.0\", default-features = false }\nanyhow = \"1.0.100\"\ntokio-stream = { version = \"0.1.18\" }\n";

#[test]
fn version_of_a_crate_by_string_reads_it() {
    // Arrange
    let versions = WorkspaceVersions::new(TOML);

    // Act
    let version = versions.version_of("anyhow");

    // Assert
    assert_eq!(version, Some(String::from("1.0.100")));
}

#[test]
fn version_of_a_crate_in_a_table_reads_its_version() {
    // Arrange
    let versions = WorkspaceVersions::new(TOML);

    // Act
    let version = versions.version_of("tokio");

    // Assert
    assert_eq!(version, Some(String::from("1.49.0")));
}

#[test]
fn version_of_an_absent_crate_is_none() {
    // Arrange
    let versions = WorkspaceVersions::new(TOML);

    // Act
    let version = versions.version_of("serde");

    // Assert
    assert_eq!(version, None);
}

#[test]
fn workspace_version_reads_the_package_version() {
    // Arrange
    let versions = WorkspaceVersions::new(TOML);

    // Act
    let version = versions.workspace_version();

    // Assert
    assert_eq!(version, "0.8.0");
}

#[test]
fn workspace_version_without_one_falls_back_to_0_3_0() {
    // Arrange
    let versions = WorkspaceVersions::new("[workspace]\n");

    // Act
    let version = versions.workspace_version();

    // Assert
    assert_eq!(version, "0.3.0");
}

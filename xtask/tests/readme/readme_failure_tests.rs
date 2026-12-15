// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use xtask::readme::readme_failure::ReadmeFailure;

#[test]
fn to_string_of_a_missing_marker_names_it() {
    // Arrange
    let failure = ReadmeFailure::MarkerMissing {
        marker: String::from("## Quick Start"),
    };

    // Act
    let shown = failure.to_string();

    // Assert
    assert_eq!(shown, "the README has no ## Quick Start");
}

#[test]
fn to_string_of_a_readme_out_of_sync_names_the_command() {
    // Arrange
    let failure = ReadmeFailure::OutOfSync;

    // Act
    let shown = failure.to_string();

    // Assert
    assert_eq!(
        shown,
        "the README's examples are out of sync -- run: cargo xtask readme"
    );
}

#[test]
fn to_string_of_an_unreadable_file_names_it_and_why() {
    // Arrange
    let failure = ReadmeFailure::Unreadable {
        path: String::from("README.md"),
        reason: String::from("denied"),
    };

    // Act
    let shown = failure.to_string();

    // Assert
    assert_eq!(shown, "could not read README.md: denied");
}

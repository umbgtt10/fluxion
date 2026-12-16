// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use xtask::process::launch_failure::LaunchFailure;

#[test]
fn to_string_names_the_program_and_the_reason() {
    // Arrange
    let failure = LaunchFailure::new("cargo", "No such file or directory (os error 2)");

    // Act
    let shown = failure.to_string();

    // Assert
    assert_eq!(
        shown,
        "failed to launch cargo: No such file or directory (os error 2)"
    );
}

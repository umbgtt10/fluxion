// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use xtask::gates::gate_failure::GateFailure;
use xtask::gates::stage_failure::StageFailure;

#[test]
fn to_string_names_the_gate_and_its_failure() {
    // Arrange
    let failure = StageFailure::new("House rules", GateFailure::RuleBroken);

    // Act
    let shown = failure.to_string();

    // Assert
    assert_eq!(shown, "House rules (a house coding rule was broken)");
}

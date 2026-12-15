// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use xtask::readme::crate_usage::CrateUsage;

#[test]
fn in_code_finds_a_use_an_attribute_and_a_qualified_path() {
    // Arrange
    let usage = CrateUsage::new(&["tokio", "anyhow", "serde", "futures"]);
    let code = "use futures::StreamExt;\n#[tokio::test]\nfn f() -> anyhow::Result<()> {}\n";

    // Act
    let used = usage.in_code(code);

    // Assert
    assert_eq!(used, vec!["tokio", "anyhow", "futures"]);
}

#[test]
fn in_use_lines_matches_the_crate_by_its_rust_name() {
    // Arrange
    let usage = CrateUsage::new(&["tokio", "tokio-stream", "thiserror"]);
    let lines = vec!["use tokio_stream::wrappers;", "use std::sync;"];

    // Act
    let used = usage.in_use_lines(&lines);

    // Assert
    assert_eq!(used, vec!["tokio-stream"]);
}

// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use xtask::readme::example_source::ExampleSource;

#[test]
fn code_drops_the_header_and_the_blank_line_after_it() {
    // Arrange
    let text = "// Copyright\n// Licensed\n// http\n\nuse tokio::sync;\n\nfn main() {}\n";

    // Act
    let code = ExampleSource::new(text).code();

    // Assert
    assert_eq!(code, "use tokio::sync;\n\nfn main() {}\n");
}

#[test]
fn split_code_keeps_the_empty_line_a_trailing_newline_leaves() {
    // Arrange
    let text = "// Copyright\n// Licensed\n// http\n\nuse tokio::sync;\n\nfn main() {}\n";

    // Act
    let code = ExampleSource::new(text).split_code();

    // Assert
    assert_eq!(code, "use tokio::sync;\n\nfn main() {}\n\n");
}

#[test]
fn use_lines_lists_only_the_lines_starting_with_use() {
    // Arrange
    let text = "// Copyright\n// Licensed\n// http\n\nuse tokio::sync;\nuse anyhow::Result;\n\nfn main() { use x; }\n";

    // Act
    let lines = ExampleSource::new(text).use_lines();

    // Assert
    assert_eq!(lines, vec!["use tokio::sync;", "use anyhow::Result;"]);
}

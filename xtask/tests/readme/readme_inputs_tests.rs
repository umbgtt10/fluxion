// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use xtask::readme::readme_inputs::ReadmeInputs;

const HEADER: &str = "// Copyright\n// Licensed\n// http\n\n";
const TOML: &str = "[workspace.package]\nversion = \"0.8.0\"\n[workspace.dependencies]\ntokio = { version = \"1.49.0\" }\nanyhow = \"1.0.100\"\n";

#[test]
fn sync_names_fluxion_and_the_crates_the_examples_use() {
    // Arrange
    let examples = [
        format!("{HEADER}use tokio::sync;\n"),
        format!("{HEADER}fn f() -> anyhow::Result<()> {{}}\n"),
        format!("{HEADER}fn g() {{}}\n"),
    ];
    let inputs = ReadmeInputs::new(String::from(TOML), examples, Vec::new());
    let readme = "## Quick Start\n```toml\nx\n```\n### Basic Usage\n```rust\na\n```\n### Chaining Multiple Operators\n```toml\nx\n```\n```rust\nb\n```\n### Stateful, Builder-like Stream Merging\n```toml\nx\n```\n```rust\nc\n```\n";

    // Act
    let synced = inputs.sync().synced(readme);

    // Assert
    let deps = "```toml\n[dependencies]\nfluxion-rx = \"0.8.0\"\nfluxion-test-utils = \"0.8.0\"\ntokio = { version = \"1.49.0\", features = [\"full\"] }\nanyhow = \"1.0.100\"\n```";
    assert_eq!(
        synced,
        Ok(format!("## Quick Start\n{deps}\n### Basic Usage\n```rust\nuse tokio::sync;\n```\n### Chaining Multiple Operators\n{deps}\n```rust\nfn f() -> anyhow::Result<()> {{}}\n```\n### Stateful, Builder-like Stream Merging\n{deps}\n```rust\nfn g() {{}}\n```\n"))
    );
}

#[test]
fn sync_names_fluxion_exec_and_what_an_exec_example_imports() {
    // Arrange
    let examples = [String::new(), String::new(), String::new()];
    let exec = vec![(
        String::from("**Sequential Processing:**"),
        format!("{HEADER}use tokio::sync;\n"),
    )];
    let inputs = ReadmeInputs::new(String::from(TOML), examples, exec);
    let readme = "**Sequential Processing:**\n**Dependencies:**\n```toml\nx\n```\n**Example:**\n```rust\ny\n```\n";

    // Act
    let section = inputs.sync().synced(&format!("## Quick Start\n```toml\n```\n### Basic Usage\n```rust\n```\n### Chaining Multiple Operators\n```toml\n```\n```rust\n```\n### Stateful, Builder-like Stream Merging\n```toml\n```\n```rust\n```\n{readme}"));

    // Assert
    assert!(section.is_ok_and(|text| text.ends_with("**Sequential Processing:**\n**Dependencies:**\n```toml\n[dependencies]\nfluxion-exec = \"0.8.0\"\ntokio = { version = \"1.49.0\", features = [\"full\"] }\n```\n**Example:**\n```rust\nuse tokio::sync;\n\n```\n")));
}

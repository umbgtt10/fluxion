// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use xtask::readme::readme_failure::ReadmeFailure;
use xtask::readme::readme_section::ReadmeSection;
use xtask::readme::readme_sync::ReadmeSync;

const README: &str = "# T\n## Quick Start\n```toml\nOLD\n```\n### Basic Usage\n```rust\nold1\n```\n### Chaining Multiple Operators\n```toml\nOLD\n```\n```rust\nold2\n```\n### Stateful, Builder-like Stream Merging\n```toml\nOLD\n```\n```rust\nold3\n```\n**Sequential Processing:**\n**Dependencies:**\n```toml\nOLDEXEC\n```\n**Example:**\n```rust\noldsub\n```\nend\n";

fn sync() -> ReadmeSync {
    ReadmeSync::new(
        String::from("```toml\nDEPS\n```"),
        [
            String::from("ex1\n"),
            String::from("ex2\n"),
            String::from("ex3\n"),
        ],
        vec![ReadmeSection {
            marker: String::from("**Sequential Processing:**"),
            dependencies: String::from("EXECDEPS"),
            code: String::from("sub\n"),
        }],
    )
}

#[test]
fn synced_of_a_readme_already_in_sync_changes_nothing() {
    // Arrange
    let sync = sync();
    let once = sync.synced(README).unwrap_or_default();

    // Act
    let twice = sync.synced(&once);

    // Assert
    assert_eq!(twice, Ok(once));
}

#[test]
fn synced_replaces_every_dependency_block_and_example() {
    // Arrange
    let sync = sync();

    // Act
    let synced = sync.synced(README);

    // Assert
    assert_eq!(
        synced,
        Ok(String::from("# T\n## Quick Start\n```toml\nDEPS\n```\n### Basic Usage\n```rust\nex1\n```\n### Chaining Multiple Operators\n```toml\nDEPS\n```\n```rust\nex2\n```\n### Stateful, Builder-like Stream Merging\n```toml\nDEPS\n```\n```rust\nex3\n```\n**Sequential Processing:**\n**Dependencies:**\n```toml\nEXECDEPS\n```\n**Example:**\n```rust\nsub\n```\nend\n"))
    );
}

#[test]
fn synced_without_a_heading_names_it() {
    // Arrange
    let sync = sync();

    // Act
    let synced = sync.synced("# nothing here\n");

    // Assert
    assert_eq!(
        synced,
        Err(ReadmeFailure::MarkerMissing {
            marker: String::from("## Quick Start"),
        })
    );
}

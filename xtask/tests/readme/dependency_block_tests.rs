// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use xtask::readme::dependency::Dependency;
use xtask::readme::dependency_block::DependencyBlock;

#[test]
fn fenced_wraps_the_lines_in_a_toml_block() {
    // Arrange
    let block = DependencyBlock::new(
        vec![Dependency {
            name: String::from("fluxion-rx"),
            version: String::from("0.8.0"),
        }],
        Vec::new(),
    );

    // Act
    let fenced = block.fenced();

    // Assert
    assert_eq!(
        fenced,
        "```toml\n[dependencies]\nfluxion-rx = \"0.8.0\"\n```"
    );
}

#[test]
fn lines_puts_the_fixed_crates_first_then_tokio_then_the_rest_sorted() {
    // Arrange
    let block = DependencyBlock::new(
        vec![Dependency {
            name: String::from("fluxion-rx"),
            version: String::from("0.8.0"),
        }],
        vec![
            Dependency {
                name: String::from("thiserror"),
                version: String::from("2.0"),
            },
            Dependency {
                name: String::from("anyhow"),
                version: String::from("1.0"),
            },
            Dependency {
                name: String::from("tokio"),
                version: String::from("1.49"),
            },
        ],
    );

    // Act
    let lines = block.lines();

    // Assert
    assert_eq!(
        lines,
        "[dependencies]\nfluxion-rx = \"0.8.0\"\ntokio = { version = \"1.49\", features = [\"full\"] }\nanyhow = \"1.0\"\nthiserror = \"2.0\""
    );
}

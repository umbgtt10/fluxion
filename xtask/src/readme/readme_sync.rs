// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::readme::readme_failure::ReadmeFailure;
use crate::readme::readme_section::ReadmeSection;

const QUICK_START: &str = "## Quick Start";
const BASIC_USAGE: &str = "### Basic Usage";
const CHAINING: &str = "### Chaining Multiple Operators";
const MERGING: &str = "### Stateful, Builder-like Stream Merging";
const DEPENDENCIES_LABEL: &str = "**Dependencies:**";
const EXAMPLE_LABEL: &str = "**Example:**";
const TOML_FENCE: &str = "```toml";
const RUST_FENCE: &str = "```rust";
const FENCE: &str = "```";
// An opening fence and its newline; a closing fence.
const OPENING: usize = 8;
const CLOSING: usize = 3;

// The README with its examples taken from the files they are tested in: the
// quick start's dependency block, then three examples each under its heading
// with a dependency block before it, then each bold-labelled section.
pub struct ReadmeSync {
    dependencies: String,
    examples: [String; 3],
    sections: Vec<ReadmeSection>,
}

impl ReadmeSync {
    pub fn new(dependencies: String, examples: [String; 3], sections: Vec<ReadmeSection>) -> Self {
        Self {
            dependencies,
            examples,
            sections,
        }
    }

    pub fn synced(&self, readme: &str) -> Result<String, ReadmeFailure> {
        let mut synced = self.with_examples(readme)?;
        for section in &self.sections {
            synced = self.with_section(&synced, section);
        }
        Ok(synced)
    }

    fn find(&self, text: &str, marker: &str, from: usize) -> Result<usize, ReadmeFailure> {
        text[from..]
            .find(marker)
            .map(|at| from + at)
            .ok_or_else(|| ReadmeFailure::MarkerMissing {
                marker: String::from(marker),
            })
    }

    fn with_examples(&self, readme: &str) -> Result<String, ReadmeFailure> {
        let quick_start = self.find(readme, QUICK_START, 0)?;
        let dependencies_start = self.find(readme, TOML_FENCE, quick_start)?;
        let dependencies_end = self.find(readme, FENCE, dependencies_start + TOML_FENCE.len())?;
        let mut synced = String::from(&readme[..dependencies_start]);
        synced.push_str(&self.dependencies);
        let mut from = dependencies_end + CLOSING;
        for (heading, example) in [BASIC_USAGE, CHAINING, MERGING].iter().zip(&self.examples) {
            let heading_at = self.find(readme, heading, 0)?;
            let code_search = if *heading == BASIC_USAGE {
                heading_at
            } else {
                let block_start = self.find(readme, TOML_FENCE, heading_at)?;
                let block_end = self.find(readme, FENCE, block_start + TOML_FENCE.len())?;
                synced.push_str(&readme[from..block_start]);
                synced.push_str(&self.dependencies);
                from = block_end + CLOSING;
                block_end
            };
            let code_start = self.find(readme, RUST_FENCE, code_search)?;
            let code_end = self.find(readme, FENCE, code_start + RUST_FENCE.len())?;
            synced.push_str(&readme[from..code_start + OPENING]);
            synced.push_str(example);
            from = code_end;
        }
        synced.push_str(&readme[from..]);
        Ok(synced)
    }

    // A section is replaced only when all of it is found, and left as it is
    // otherwise.
    fn with_section(&self, readme: &str, section: &ReadmeSection) -> String {
        let found = (|| {
            let label = readme.find(&section.marker)?;
            let dependencies_label = label + readme[label..].find(DEPENDENCIES_LABEL)?;
            let dependencies_start =
                dependencies_label + readme[dependencies_label..].find(TOML_FENCE)?;
            let after = dependencies_start + TOML_FENCE.len();
            let dependencies_end = after + readme[after..].find(FENCE)?;
            let example_label =
                dependencies_end + readme[dependencies_end..].find(EXAMPLE_LABEL)?;
            let example_start = example_label + readme[example_label..].find(RUST_FENCE)?;
            let after = example_start + RUST_FENCE.len();
            let example_end = after + readme[after..].find(FENCE)?;
            Some((
                dependencies_start,
                dependencies_end,
                example_start,
                example_end,
            ))
        })();
        let Some((dependencies_start, dependencies_end, example_start, example_end)) = found else {
            return String::from(readme);
        };
        let mut synced = String::from(&readme[..dependencies_start + OPENING]);
        synced.push_str(&section.dependencies);
        synced.push('\n');
        synced.push_str(&readme[dependencies_end..example_start + OPENING]);
        synced.push_str(&section.code);
        synced.push_str(&readme[example_end..]);
        synced
    }
}

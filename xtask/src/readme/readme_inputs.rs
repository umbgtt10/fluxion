// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::readme::crate_usage::CrateUsage;
use crate::readme::dependency::Dependency;
use crate::readme::dependency_block::DependencyBlock;
use crate::readme::example_source::ExampleSource;
use crate::readme::readme_section::ReadmeSection;
use crate::readme::readme_sync::ReadmeSync;
use crate::readme::workspace_versions::WorkspaceVersions;

const EXAMPLE_CRATES: [&str; 6] = [
    "tokio",
    "futures",
    "anyhow",
    "serde",
    "tracing",
    "async-trait",
];
const EXEC_CRATES: [&str; 5] = ["tokio", "tokio-stream", "tokio-util", "anyhow", "thiserror"];

// What the README is synced from: the workspace manifest, the three examples
// of the quick start, and each bold-labelled section's example by its label.
pub struct ReadmeInputs {
    manifest: String,
    examples: [String; 3],
    sections: Vec<(String, String)>,
}

impl ReadmeInputs {
    pub fn new(manifest: String, examples: [String; 3], sections: Vec<(String, String)>) -> Self {
        Self {
            manifest,
            examples,
            sections,
        }
    }

    pub fn sync(&self) -> ReadmeSync {
        let versions = WorkspaceVersions::new(&self.manifest);
        let version = versions.workspace_version();
        let codes = self
            .examples
            .clone()
            .map(|text| ExampleSource::new(&text).code());
        let used = CrateUsage::new(&EXAMPLE_CRATES).in_code(&codes.concat());
        let dependencies = DependencyBlock::new(
            vec![
                Dependency {
                    name: String::from("fluxion-rx"),
                    version: version.clone(),
                },
                Dependency {
                    name: String::from("fluxion-test-utils"),
                    version: version.clone(),
                },
            ],
            self.versioned(&versions, used),
        );
        let sections = self
            .sections
            .iter()
            .map(|(marker, text)| {
                let source = ExampleSource::new(text);
                let lines = source.use_lines();
                let used = CrateUsage::new(&EXEC_CRATES)
                    .in_use_lines(&lines.iter().map(String::as_str).collect::<Vec<&str>>());
                let block = DependencyBlock::new(
                    vec![Dependency {
                        name: String::from("fluxion-exec"),
                        version: version.clone(),
                    }],
                    self.versioned(&versions, used),
                );
                ReadmeSection {
                    marker: marker.clone(),
                    dependencies: block.lines(),
                    code: source.split_code(),
                }
            })
            .collect();
        ReadmeSync::new(dependencies.fenced(), codes, sections)
    }

    // The crates used whose version the manifest names; one it does not name
    // is left out.
    fn versioned(&self, versions: &WorkspaceVersions, used: Vec<String>) -> Vec<Dependency> {
        used.into_iter()
            .filter_map(|name| {
                versions
                    .version_of(&name)
                    .map(|version| Dependency { name, version })
            })
            .collect()
    }
}

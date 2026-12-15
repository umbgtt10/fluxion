// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use regex::escape;
use regex::Regex;

const FALLBACK_VERSION: &str = "0.3.0";

// The versions the workspace manifest names: the workspace's own, and each
// dependency's, written either as a table with a version or as a string.
pub struct WorkspaceVersions {
    toml: String,
}

impl WorkspaceVersions {
    pub fn new(toml: &str) -> Self {
        Self {
            toml: String::from(toml),
        }
    }

    pub fn version_of(&self, name: &str) -> Option<String> {
        let escaped = escape(name);
        let in_table =
            Regex::new(&format!(r#"{escaped}\s*=\s*\{{\s*version\s*=\s*"([^"]+)""#)).ok()?;
        let as_string = Regex::new(&format!(r#"{escaped}\s*=\s*"([^"]+)""#)).ok()?;
        in_table
            .captures(&self.toml)
            .or_else(|| as_string.captures(&self.toml))
            .map(|found| String::from(&found[1]))
    }

    pub fn workspace_version(&self) -> String {
        Regex::new(r#"\[workspace\.package\][\s\S]*?version\s*=\s*"([^"]+)""#)
            .ok()
            .and_then(|pattern| {
                pattern
                    .captures(&self.toml)
                    .map(|found| String::from(&found[1]))
            })
            .unwrap_or_else(|| String::from(FALLBACK_VERSION))
    }
}

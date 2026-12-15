// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use regex::escape;
use regex::Regex;

// Which of a list of crates an example uses: by a `use`, an attribute or a
// qualified path in its code, or by its `use` lines alone.
pub struct CrateUsage {
    candidates: Vec<String>,
}

impl CrateUsage {
    pub fn new(candidates: &[&str]) -> Self {
        Self {
            candidates: candidates.iter().map(|name| String::from(*name)).collect(),
        }
    }

    pub fn in_code(&self, code: &str) -> Vec<String> {
        self.candidates
            .iter()
            .filter(|name| {
                let escaped = escape(name);
                Regex::new(&format!(
                    r"use\s+{escaped}(::|\s|;)|#\[\s*{escaped}::|{escaped}::"
                ))
                .is_ok_and(|pattern| pattern.is_match(code))
            })
            .cloned()
            .collect()
    }

    pub fn in_use_lines(&self, lines: &[&str]) -> Vec<String> {
        self.candidates
            .iter()
            .filter(|name| {
                let rust_name = escape(&name.replace('-', "_"));
                Regex::new(&format!(r"use\s+{rust_name}(::|\s|;)"))
                    .is_ok_and(|pattern| lines.iter().any(|line| pattern.is_match(line)))
            })
            .cloned()
            .collect()
    }
}

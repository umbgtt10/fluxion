// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use regex::escape;
use regex::Regex;

// The pages rustdoc generated for a crate, searched for a symbol: present as a
// re-export's anchor or as a link to its own trait, struct, type or enum page.
pub struct SymbolScan {
    pages: Vec<String>,
}

impl SymbolScan {
    pub fn new(pages: Vec<String>) -> Self {
        Self { pages }
    }

    pub fn finds(&self, symbol: &str) -> bool {
        let escaped = escape(symbol);
        Regex::new(&format!(
            r"(id=.reexport\.{escaped}|href=.(trait|struct|type|enum)\.{escaped}\.html)"
        ))
        .is_ok_and(|pattern| self.pages.iter().any(|page| pattern.is_match(page)))
    }
}

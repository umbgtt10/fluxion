// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::readme::dependency::Dependency;

const TOKIO: &str = "tokio";

// A README's dependency block: the crates it always names, tokio with every
// feature if the example uses it, then the other crates it uses, by name.
pub struct DependencyBlock {
    fixed: Vec<Dependency>,
    used: Vec<Dependency>,
}

impl DependencyBlock {
    pub fn new(fixed: Vec<Dependency>, used: Vec<Dependency>) -> Self {
        Self { fixed, used }
    }

    pub fn fenced(&self) -> String {
        format!("```toml\n{}\n```", self.lines())
    }

    pub fn lines(&self) -> String {
        let mut lines = vec![String::from("[dependencies]")];
        lines.extend(
            self.fixed
                .iter()
                .map(|dependency| format!("{} = \"{}\"", dependency.name, dependency.version)),
        );
        if let Some(tokio) = self.used.iter().find(|dependency| dependency.name == TOKIO) {
            lines.push(format!(
                "tokio = {{ version = \"{}\", features = [\"full\"] }}",
                tokio.version
            ));
        }
        let mut others: Vec<&Dependency> = self
            .used
            .iter()
            .filter(|dependency| dependency.name != TOKIO)
            .collect();
        others.sort();
        lines.extend(
            others
                .iter()
                .map(|dependency| format!("{} = \"{}\"", dependency.name, dependency.version)),
        );
        lines.join("\n")
    }
}

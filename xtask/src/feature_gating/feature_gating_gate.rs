// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::feature_gating::compilation::Compilation;
use crate::feature_gating::doc_pages::DocPages;
use crate::feature_gating::feature_check::FeatureCheck;
use crate::feature_gating::symbol_scan::SymbolScan;
use crate::gates::gate::Gate;
use crate::gates::gate_failure::GateFailure;
use crate::process::command_runner::CommandRunner;

// Each runtime feature held to what it exposes: the compilations first, then
// each runtime's docs, generated afresh, searched for the symbols they must and
// must not show. Every check runs, and the failures are counted together.
pub struct FeatureGatingGate<'a> {
    runner: &'a dyn CommandRunner,
    pages: &'a dyn DocPages,
    manifest_path: String,
    compilations: Vec<Compilation>,
    symbols: Vec<FeatureCheck>,
}

impl<'a> FeatureGatingGate<'a> {
    pub fn new(
        runner: &'a dyn CommandRunner,
        pages: &'a dyn DocPages,
        manifest_path: String,
        compilations: Vec<Compilation>,
        symbols: Vec<FeatureCheck>,
    ) -> Self {
        Self {
            runner,
            pages,
            manifest_path,
            compilations,
            symbols,
        }
    }

    fn args(&self, command: &str, package: &str, features: &str, docs: bool) -> Vec<String> {
        let mut args = vec![
            String::from(command),
            String::from("--manifest-path"),
            self.manifest_path.clone(),
            String::from("--package"),
            String::from(package),
        ];
        if docs {
            args.push(String::from("--no-deps"));
        }
        args.extend([
            String::from("--quiet"),
            String::from("--no-default-features"),
            String::from("--features"),
            String::from(features),
        ]);
        args
    }

    fn compilation_fails(&self, package: &str, features: &str) -> Result<bool, GateFailure> {
        let code = self
            .runner
            .run_streaming("cargo", &self.args("check", package, features, false))?;
        Ok(code != Some(0))
    }

    // A doc build's own failures do not stop it: what counts is whether the
    // pages appeared, and what they hold.
    fn symbol_failures(&self, check: &FeatureCheck) -> Result<usize, GateFailure> {
        let crate_name = check.package.replace('-', "_");
        self.pages.clear(&crate_name);
        self.runner.run_streaming(
            "cargo",
            &self.args("doc", &check.package, &check.features, true),
        )?;
        let Some(pages) = self.pages.read(&crate_name) else {
            eprintln!("  {} {}: no docs generated", check.package, check.features);
            return Ok(1);
        };
        let scan = SymbolScan::new(pages);
        let missing = check.expected.iter().filter(|symbol| !scan.finds(symbol));
        let unwanted = check.unexpected.iter().filter(|symbol| scan.finds(symbol));
        let mut failures = 0;
        for symbol in missing {
            eprintln!("  {} {}: missing {symbol}", check.package, check.features);
            failures += 1;
        }
        for symbol in unwanted {
            eprintln!(
                "  {} {}: should not have {symbol}",
                check.package, check.features
            );
            failures += 1;
        }
        Ok(failures)
    }
}

impl Gate for FeatureGatingGate<'_> {
    fn label(&self) -> String {
        String::from("Feature gating")
    }

    fn run(&self) -> Result<(), GateFailure> {
        let mut failures = 0;
        for compilation in &self.compilations {
            if self.compilation_fails(&compilation.package, &compilation.features)? {
                eprintln!(
                    "  {} {}: does not compile",
                    compilation.package, compilation.features
                );
                failures += 1;
            }
        }
        for check in &self.symbols {
            failures += self.symbol_failures(check)?;
        }
        match failures {
            0 => Ok(()),
            failures => Err(GateFailure::FeatureGatingBroken { failures }),
        }
    }
}

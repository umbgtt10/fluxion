// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::feature_gating::compilation::Compilation;
use crate::feature_gating::feature_check::FeatureCheck;

const RUNTIMES: [&str; 4] = [
    "runtime-tokio",
    "runtime-smol",
    "runtime-async-std",
    "runtime-embassy",
];
// Built natively as well: off wasm32 runtime-wasm brings no runtime, so it
// exposes no time operator there, and the crate must still compile with it.
const WASM: &str = "runtime-wasm";
const SPAWNING_RUNTIMES: [&str; 3] = ["runtime-tokio", "runtime-smol", "runtime-async-std"];
const STREAM_OPERATORS: [&str; 23] = [
    "CombineLatestExt",
    "CombineWithPreviousExt",
    "DistinctUntilChangedExt",
    "DistinctUntilChangedByExt",
    "EmitWhenExt",
    "FilterOrderedExt",
    "IntoFluxionStream",
    "MapOrderedExt",
    "OnErrorExt",
    "OrderedStreamExt",
    "SampleRatioExt",
    "ScanOrderedExt",
    "SkipItemsExt",
    "StartWithExt",
    "TakeItemsExt",
    "TakeLatestWhenExt",
    "TapExt",
    "TakeWhileExt",
    "WindowByCountExt",
    "WithLatestFromExt",
    "CombinedState",
    "MergedStream",
    "WithPrevious",
];
const SPAWNING_STREAM_OPERATORS: [&str; 4] = [
    "PartitionExt",
    "ShareExt",
    "FluxionShared",
    "PartitionedStream",
];
const TIME_OPERATORS: [&str; 6] = [
    "DebounceExt",
    "ThrottleExt",
    "DelayExt",
    "SampleExt",
    "TimeoutExt",
    "InstantTimestamped",
];
const EXEC_OPERATORS: [&str; 2] = ["SubscribeExt", "SubscribeLatestExt"];
// The operators, the subscriptions and the time operators, one crate since the
// consolidation: each runtime's docs are still held to each part's list.
const STREAM: &str = "fluxion-rx";
const EXEC: &str = "fluxion-rx";
const STREAM_TIME: &str = "fluxion-rx";
const EMBASSY: &str = "runtime-embassy";

// What each runtime exposes: fluxion-rx compiles under each; under every
// runtime that spawns tasks, the stream, exec and time modules expose all their
// operators; under Embassy, which cannot, the stream module leaves out the ones
// that spawn, and the time module exposes all of its own.
pub struct FeatureChecks {
    runtimes: Vec<String>,
}

impl FeatureChecks {
    pub fn new() -> Self {
        Self {
            runtimes: RUNTIMES
                .iter()
                .map(|runtime| String::from(*runtime))
                .collect(),
        }
    }

    pub fn compilations(&self) -> Vec<Compilation> {
        self.runtimes
            .iter()
            .map(String::as_str)
            .chain([WASM])
            .map(|features| Compilation {
                package: String::from(STREAM),
                features: String::from(features),
            })
            .collect()
    }

    pub fn symbols(&self) -> Vec<FeatureCheck> {
        let names = |symbols: &[&str]| -> Vec<String> {
            symbols.iter().map(|symbol| String::from(*symbol)).collect()
        };
        let check =
            |package: &str, runtime: &str, expected: Vec<String>, unexpected: Vec<String>| {
                FeatureCheck {
                    package: String::from(package),
                    features: String::from(runtime),
                    expected,
                    unexpected,
                }
            };
        let every_stream_operator = [
            STREAM_OPERATORS.as_slice(),
            SPAWNING_STREAM_OPERATORS.as_slice(),
        ]
        .concat();
        let mut checks: Vec<FeatureCheck> = SPAWNING_RUNTIMES
            .iter()
            .map(|runtime| check(STREAM, runtime, names(&every_stream_operator), Vec::new()))
            .collect();
        checks.push(check(
            STREAM,
            EMBASSY,
            names(&STREAM_OPERATORS),
            names(&SPAWNING_STREAM_OPERATORS),
        ));
        checks.extend(
            SPAWNING_RUNTIMES
                .iter()
                .map(|runtime| check(EXEC, runtime, names(&EXEC_OPERATORS), Vec::new())),
        );
        checks.extend(
            self.runtimes
                .iter()
                .map(|runtime| check(STREAM_TIME, runtime, names(&TIME_OPERATORS), Vec::new())),
        );
        checks
    }
}

impl Default for FeatureChecks {
    fn default() -> Self {
        Self::new()
    }
}

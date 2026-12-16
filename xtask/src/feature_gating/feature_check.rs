// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

// One runtime's docs held to what it exposes: the package built with only that
// feature, the symbols its docs must show, and those they must not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeatureCheck {
    pub package: String,
    pub features: String,
    pub expected: Vec<String>,
    pub unexpected: Vec<String>,
}

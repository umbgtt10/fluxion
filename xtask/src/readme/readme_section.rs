// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

// A section of the README under a bold label, holding a dependency block and an
// example after it, each replaced in place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadmeSection {
    pub marker: String,
    pub dependencies: String,
    pub code: String,
}

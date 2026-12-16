// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::gates::gate_failure::GateFailure;

pub trait Gate {
    fn label(&self) -> String;

    fn run(&self) -> Result<(), GateFailure>;
}

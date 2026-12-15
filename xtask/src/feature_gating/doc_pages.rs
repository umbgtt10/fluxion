// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

// The HTML pages rustdoc generates for a crate, by the crate's name with
// underscores.
pub trait DocPages {
    fn clear(&self, crate_name: &str);

    fn read(&self, crate_name: &str) -> Option<Vec<String>>;
}

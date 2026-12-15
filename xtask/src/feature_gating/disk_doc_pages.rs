// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::feature_gating::doc_pages::DocPages;
use std::fs::read_dir;
use std::fs::read_to_string;
use std::fs::remove_dir_all;
use std::path::PathBuf;

// The pages under target/doc/<crate>, the folder's own top-level HTML files.
pub struct DiskDocPages {
    doc_root: PathBuf,
}

impl DiskDocPages {
    pub fn new(doc_root: PathBuf) -> Self {
        Self { doc_root }
    }
}

impl DocPages for DiskDocPages {
    fn clear(&self, crate_name: &str) {
        let _ = remove_dir_all(self.doc_root.join(crate_name));
    }

    fn read(&self, crate_name: &str) -> Option<Vec<String>> {
        let entries = read_dir(self.doc_root.join(crate_name)).ok()?;
        Some(
            entries
                .filter_map(Result::ok)
                .map(|entry| entry.path())
                .filter(|path| {
                    path.extension()
                        .is_some_and(|extension| extension == "html")
                })
                .filter_map(|path| read_to_string(path).ok())
                .collect(),
        )
    }
}

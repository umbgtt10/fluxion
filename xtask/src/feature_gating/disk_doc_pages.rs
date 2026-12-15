// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::feature_gating::doc_pages::DocPages;
use std::fs::read_dir;
use std::fs::read_to_string;
use std::fs::remove_dir_all;
use std::path::Path;
use std::path::PathBuf;

// The pages under target/doc/<crate>, its modules' folders included: the
// operators' pages sit under the module that holds them.
pub struct DiskDocPages {
    doc_root: PathBuf,
}

impl DiskDocPages {
    pub fn new(doc_root: PathBuf) -> Self {
        Self { doc_root }
    }

    fn pages_under(folder: &Path) -> Vec<String> {
        let Ok(entries) = read_dir(folder) else {
            return Vec::new();
        };
        entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .flat_map(|path| {
                if path.is_dir() {
                    Self::pages_under(&path)
                } else if path
                    .extension()
                    .is_some_and(|extension| extension == "html")
                {
                    read_to_string(path).into_iter().collect()
                } else {
                    Vec::new()
                }
            })
            .collect()
    }
}

impl DocPages for DiskDocPages {
    fn clear(&self, crate_name: &str) {
        let _ = remove_dir_all(self.doc_root.join(crate_name));
    }

    fn read(&self, crate_name: &str) -> Option<Vec<String>> {
        let folder = self.doc_root.join(crate_name);
        folder.is_dir().then(|| Self::pages_under(&folder))
    }
}

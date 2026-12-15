// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use std::cell::RefCell;
use xtask::feature_gating::doc_pages::DocPages;

pub struct FakeDocPages {
    cleared: RefCell<Vec<String>>,
    pages: Option<Vec<String>>,
}

impl FakeDocPages {
    pub fn new(pages: Vec<String>) -> Self {
        Self {
            cleared: RefCell::new(Vec::new()),
            pages: Some(pages),
        }
    }

    pub fn missing() -> Self {
        Self {
            cleared: RefCell::new(Vec::new()),
            pages: None,
        }
    }

    pub fn cleared(&self) -> Vec<String> {
        self.cleared.borrow().clone()
    }
}

impl DocPages for FakeDocPages {
    fn clear(&self, crate_name: &str) {
        self.cleared.borrow_mut().push(String::from(crate_name));
    }

    fn read(&self, _crate_name: &str) -> Option<Vec<String>> {
        self.pages.clone()
    }
}

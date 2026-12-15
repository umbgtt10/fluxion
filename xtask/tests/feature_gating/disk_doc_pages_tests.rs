// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use std::env::temp_dir;
use std::fs::create_dir_all;
use std::fs::write;
use std::path::PathBuf;
use std::process::id;
use xtask::feature_gating::disk_doc_pages::DiskDocPages;
use xtask::feature_gating::doc_pages::DocPages;

fn doc_root(test: &str) -> PathBuf {
    temp_dir().join(format!("fluxion-xtask-{}-{test}", id()))
}

#[test]
fn clear_removes_the_crate_folder() {
    // Arrange
    let root = doc_root("clear");
    create_dir_all(root.join("fluxion_rx")).unwrap_or_default();
    write(root.join("fluxion_rx").join("index.html"), "x").unwrap_or_default();
    let pages = DiskDocPages::new(root.clone());

    // Act
    pages.clear("fluxion_rx");

    // Assert
    assert!(!root.join("fluxion_rx").exists());
}

#[test]
fn read_collects_the_pages_of_every_module_folder() {
    // Arrange
    let root = doc_root("read");
    create_dir_all(root.join("fluxion_rx").join("stream")).unwrap_or_default();
    write(root.join("fluxion_rx").join("index.html"), "root").unwrap_or_default();
    write(
        root.join("fluxion_rx").join("stream").join("index.html"),
        "stream",
    )
    .unwrap_or_default();
    write(root.join("fluxion_rx").join("search.js"), "script").unwrap_or_default();
    let pages = DiskDocPages::new(root);

    // Act
    let mut read = pages.read("fluxion_rx").unwrap_or_default();

    // Assert
    read.sort();
    assert_eq!(read, vec![String::from("root"), String::from("stream")]);
}

#[test]
fn read_of_a_crate_with_no_docs_is_none() {
    // Arrange
    let pages = DiskDocPages::new(doc_root("none"));

    // Act
    let read = pages.read("fluxion_rx");

    // Assert
    assert_eq!(read, None);
}

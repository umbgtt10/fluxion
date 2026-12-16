// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use xtask::feature_gating::symbol_scan::SymbolScan;

#[test]
fn finds_a_re_export_by_its_anchor() {
    // Arrange
    let scan = SymbolScan::new(vec![String::from("<a id=\"reexport.PartitionExt\"></a>")]);

    // Act
    let found = scan.finds("PartitionExt");

    // Assert
    assert!(found);
}

#[test]
fn finds_a_trait_struct_type_or_enum_by_its_page_link() {
    // Arrange
    let scan = SymbolScan::new(vec![String::from(
        "<a href=\"trait.TapExt.html\"></a><a href=\"struct.MergedStream.html\"></a><a href='type.T.html'></a><a href=\"enum.E.html\"></a>",
    )]);

    // Act
    let found = ["TapExt", "MergedStream", "T", "E"].map(|symbol| scan.finds(symbol));

    // Assert
    assert_eq!(found, [true, true, true, true]);
}

#[test]
fn finds_nothing_for_a_symbol_named_only_in_text() {
    // Arrange
    let scan = SymbolScan::new(vec![String::from("<p>ShareExt is absent here</p>")]);

    // Act
    let found = scan.finds("ShareExt");

    // Assert
    assert!(!found);
}

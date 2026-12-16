// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use fluxion_core::cancellation_token::CancellationToken;
use fluxion_core::cancelled::Cancelled;
use futures::FutureExt;

#[test]
fn new_on_cancelled_token_ready_at_first_poll() {
    // Arrange
    let token = CancellationToken::new();
    token.cancel();

    // Act
    let polled = Cancelled::new(&token).now_or_never();

    // Assert
    assert_eq!(polled, Some(()));
}

#[test]
fn new_on_live_token_pending_at_first_poll() {
    // Arrange
    let token = CancellationToken::new();

    // Act
    let polled = Cancelled::new(&token).now_or_never();

    // Assert
    assert_eq!(polled, None);
}

// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use embassy_time::Instant;
use fluxion_rx::runtime::impls::embassy::embassy_instant::EmbassyInstant;

#[test]
fn from_embassy_then_into_embassy_returns_the_instant() {
    // Arrange
    let instant = Instant::from_ticks(42);

    // Act
    let round_trip = EmbassyInstant::from_embassy(instant).into_embassy();

    // Assert
    assert_eq!(round_trip, instant);
}

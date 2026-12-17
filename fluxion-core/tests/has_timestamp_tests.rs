// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use core::ptr;
use fluxion_core::has_timestamp::HasTimestamp;

pub struct ThreadBoundReading {
    stamp: *const u8,
}

impl HasTimestamp for ThreadBoundReading {
    type Timestamp = *const u8;

    fn timestamp(&self) -> Self::Timestamp {
        self.stamp
    }
}

#[test]
fn timestamp_thread_bound_stamp_without_multi_threaded_is_accepted() {
    // Arrange
    let stamp = ptr::null::<u8>().wrapping_add(7);
    let reading = ThreadBoundReading { stamp };

    // Act
    let timestamp = reading.timestamp();

    // Assert
    assert_eq!(timestamp, stamp);
}

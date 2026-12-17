// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::domain::models::User;
use fluxion_core::cancellation_token::CancellationToken;
use futures::FutureExt;
use futures::channel::mpsc::UnboundedSender;
use std::sync::atomic::{AtomicU64, Ordering};
use tokio::time::{Duration, sleep};

pub struct LegacyDatabase {
    user_id_counter: AtomicU64,
}

impl LegacyDatabase {
    pub fn new() -> Self {
        Self {
            user_id_counter: AtomicU64::new(1000),
        }
    }

    pub async fn poll_users(self, tx: UnboundedSender<User>, cancel: CancellationToken) {
        println!("  Legacy Database: Polling for new users (every 3s)");

        let names = [
            "Alice Smith",
            "Bob Jones",
            "Carol Davis",
            "David Wilson",
            "Eve Martinez",
        ];

        loop {
            futures::select! {
                _ = cancel.cancelled().fuse() => {
                    println!("  Legacy Database: Shutting down");
                    break;
                }
                _ = sleep(Duration::from_secs(3)).fuse() => {
                    let user_id = self.user_id_counter.fetch_add(1, Ordering::SeqCst);
                    let name = names[user_id as usize % names.len()];

                    let user = User {
                        id: user_id,
                        name: name.to_string(),
                        email: format!("{}@legacy.com", name.to_lowercase().replace(' ', ".")),
                    };

                    let _json = serde_json::to_string(&user).unwrap();

                    if tx.unbounded_send(user).is_err() {
                        break;
                    }
                }
            }
        }
    }
}

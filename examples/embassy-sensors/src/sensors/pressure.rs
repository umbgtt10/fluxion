// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::info;
use crate::types::pressure::Pressure;
use embassy_time::Duration;
use fluxion_core::cancellation_token::CancellationToken;
use fluxion_rx::runtime::impls::embassy::embassy_timer::EmbassyTimer;
use fluxion_rx::runtime::timer::Timer;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

#[embassy_executor::task]
pub async fn pressure_sensor(tx: async_channel::Sender<Pressure>, cancel: CancellationToken) {
    info!("Pressure sensor task started");

    let timer = EmbassyTimer;
    let mut rng = ChaCha8Rng::seed_from_u64(67890);

    loop {
        if cancel.is_cancelled() {
            break;
        }

        let pressure = Pressure {
            value_hpa: rng.random_range(950..=1050),
            timestamp: timer.now(),
        };

        info!("Sensor: {} hPa", pressure.value_hpa);
        if tx.send(pressure).await.is_err() {
            info!("Channel closed, stopping sensor");
            break;
        }

        let timeout = rng.random_range(100..=1000);
        embassy_time::Timer::after(Duration::from_millis(timeout)).await;
    }

    info!("Pressure sensor task stopped");
}

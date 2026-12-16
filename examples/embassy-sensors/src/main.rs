// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

//! Embassy sensor fusion: fluxion on `no_std` with Embassy, under QEMU.
//!
//! Three sensor tasks feed three pipelines (`src/fusion.rs`):
//! - temperature: tap -> distinct_until_changed -> debounce(500ms)
//! - pressure: distinct_until_changed_by -> filter_ordered -> throttle(750ms)
//! - humidity: window_by_count(2) -> skip_items(1) -> sample(100ms)
//!
//! `merge_with` folds them into one `SensorAggregate`, logged through semihosting. The example stops after 30
//! seconds, its tasks cancelled through a `CancellationToken`.

#![no_std]
#![no_main]

extern crate alloc;

mod aggregate;
mod fusion;
mod heap;
mod logging;
mod sensors;
mod time_driver;
mod types;

use crate::heap::init_heap;
use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};
use fluxion_core::cancellation_token::CancellationToken;
use fusion::fusion_task;
use sensors::{
    humidity::humidity_sensor, pressure::pressure_sensor, temperature::temperature_sensor,
};

use panic_semihosting as _;

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    init_heap();

    info!("Embassy Sensor Fusion System Starting");
    info!("Runtime: 30 seconds");

    let mut p = cortex_m::Peripherals::take().unwrap();
    time_driver::init(&mut p.SYST);
    info!("Time driver initialized");

    let cancel = CancellationToken::new();

    let (temp_tx, temp_rx) = async_channel::unbounded();
    let (pressure_tx, pressure_rx) = async_channel::unbounded();
    let (humidity_tx, humidity_rx) = async_channel::unbounded();

    spawner
        .spawn(temperature_sensor(temp_tx, cancel.clone()))
        .ok();
    spawner
        .spawn(pressure_sensor(pressure_tx, cancel.clone()))
        .ok();
    spawner
        .spawn(humidity_sensor(humidity_tx, cancel.clone()))
        .ok();

    spawner
        .spawn(fusion_task(
            temp_rx,
            pressure_rx,
            humidity_rx,
            cancel.clone(),
        ))
        .ok();

    Timer::after(Duration::from_secs(30)).await;

    info!(" Timeout reached - initiating shutdown");
    cancel.cancel();

    Timer::after(Duration::from_millis(500)).await;
    info!(" System shutdown complete");

    use cortex_m_semihosting::debug::{self, EXIT_SUCCESS};
    debug::exit(EXIT_SUCCESS);
}

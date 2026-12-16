// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::source::SensorStreams;
use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::timestamped::Timestamped;
use fluxion_rx::stream::combine_latest::combine_latest_ext::CombineLatestExt;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::stream::share::fluxion_shared::FluxionShared;
use fluxion_rx::stream::share::fluxion_shared::SharedBoxStream;
use fluxion_rx::stream::share::share_ext::ShareExt;
use fluxion_rx::time::wasm_timestamped::WasmTimestamped;

pub struct CombinedStream {
    combined: FluxionShared<WasmTimestamped<u32>>,
}

impl CombinedStream {
    pub fn new(sensors: &SensorStreams) -> Self {
        let combined = sensors
            .sensor1()
            .subscribe()
            .unwrap()
            .combine_latest(
                vec![
                    sensors.sensor2().subscribe().unwrap(),
                    sensors.sensor3().subscribe().unwrap(),
                ],
                |state| {
                    let values = state.values();
                    let sum: u32 = values.iter().map(|v| v.value).sum();
                    sum.is_multiple_of(3)
                },
            )
            .map_ordered(|state| {
                let values = state.values();
                let sum: u32 = values.iter().map(|v| v.value).sum();
                WasmTimestamped::with_timestamp(sum, state.timestamp())
            })
            .share();

        Self { combined }
    }

    pub fn subscribe(&self) -> SharedBoxStream<WasmTimestamped<u32>> {
        Box::pin(self.combined.subscribe().unwrap())
    }
}

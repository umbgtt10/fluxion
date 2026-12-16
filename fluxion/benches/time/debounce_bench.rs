// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use async_channel::unbounded;
use criterion::{BenchmarkId, Criterion, Throughput};
use fluxion_rx::runtime::impls::tokio::tokio_timer::TokioTimer;
use fluxion_rx::runtime::timer::Timer;
use fluxion_rx::stream::into_fluxion_stream::into_fluxion_stream::IntoFluxionStream;
use fluxion_rx::time::debounce::debounce_ext::DebounceExt;
use fluxion_rx::time::tokio_timestamped::TokioTimestamped;
use futures::StreamExt;
use std::hint::black_box;
use std::time::Duration;
use tokio::runtime::Builder;
use tokio::time::advance;

pub fn bench_debounce(c: &mut Criterion) {
    let mut group = c.benchmark_group("debounce_overhead");
    let durations = [Duration::from_millis(10), Duration::from_secs(1)];

    for &duration in &durations {
        group.throughput(Throughput::Elements(1));
        group.bench_with_input(
            BenchmarkId::from_parameter(format!("{:?}", duration)),
            &duration,
            |bencher, &duration| {
                bencher.iter(|| {
                    let rt = Builder::new_current_thread()
                        .enable_time()
                        .start_paused(true)
                        .build()
                        .unwrap();

                    rt.block_on(async {
                        let (tx, rx) = unbounded();
                        let stream = rx.into_fluxion_stream().debounce(duration);
                        let mut stream = Box::pin(stream);

                        tx.try_send(TokioTimestamped::new(1, TokioTimer.now()))
                            .unwrap();

                        advance(duration).await;

                        let item = stream.next().await;
                        black_box(item);
                    });
                });
            },
        );
    }

    group.finish();
}

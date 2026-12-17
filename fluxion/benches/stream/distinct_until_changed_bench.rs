// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use criterion::{BenchmarkId, Criterion, Throughput};
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::stream::distinct_until_changed::distinct_until_changed_ext::DistinctUntilChangedExt;
use fluxion_test_utils::sequenced::Sequenced;
use futures::{
    Stream,
    stream::{self, StreamExt},
};
use std::hint::black_box;
use std::iter::repeat_n;
use tokio::runtime::Runtime;

fn make_stream_with_duplicates(
    size: usize,
    duplicate_factor: usize,
) -> impl Stream<Item = StreamItem<Sequenced<i32>>> {
    let items: Vec<Sequenced<i32>> = (0..size)
        .flat_map(|i| {
            repeat_n(
                Sequenced::new(i as i32 / duplicate_factor as i32),
                duplicate_factor,
            )
        })
        .take(size)
        .collect();
    stream::iter(items).map(StreamItem::Value)
}

fn make_stream_alternating(size: usize) -> impl Stream<Item = StreamItem<Sequenced<i32>>> {
    let items: Vec<Sequenced<i32>> = (0..size).map(|i| Sequenced::new((i % 2) as i32)).collect();
    stream::iter(items).map(StreamItem::Value)
}

pub fn bench_distinct_until_changed(c: &mut Criterion) {
    let mut group = c.benchmark_group("distinct_until_changed");
    let sizes = [100usize, 1000usize, 10000];
    let duplicate_factors = [1usize, 2usize, 5usize, 10usize];

    for &size in &sizes {
        for &dup_factor in &duplicate_factors {
            let id = BenchmarkId::from_parameter(format!("m{size}_dup{dup_factor}"));
            group.throughput(Throughput::Elements(size as u64));
            group.bench_with_input(id, &(size, dup_factor), |bencher, &(size, dup_factor)| {
                let setup = || make_stream_with_duplicates(size, dup_factor);

                bencher.iter_with_setup(setup, |stream| {
                    let rt = Runtime::new().unwrap();
                    rt.block_on(async move {
                        let distinct = stream.distinct_until_changed();
                        let mut s = Box::pin(distinct);
                        while let Some(v) = s.next().await {
                            black_box(v);
                        }
                    });
                });
            });
        }
    }

    group.finish();

    let mut group = c.benchmark_group("distinct_until_changed_worst_case");
    let sizes = [100usize, 1000usize, 10000];

    for &size in &sizes {
        let id = BenchmarkId::from_parameter(format!("m{size}_alternating"));
        group.throughput(Throughput::Elements(size as u64));
        group.bench_with_input(id, &size, |bencher, &size| {
            let setup = || {
                let stream = make_stream_alternating(size);
                stream.distinct_until_changed()
            };

            bencher.iter_with_setup(setup, |distinct| {
                let rt = Runtime::new().unwrap();
                rt.block_on(async move {
                    let mut s = Box::pin(distinct);
                    while let Some(v) = s.next().await {
                        black_box(v);
                    }
                });
            });
        });
    }

    group.finish();
}

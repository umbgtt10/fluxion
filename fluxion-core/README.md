# fluxion-core

> Part of [Fluxion](../README.md), a reactive streams library for Rust.

The traits and types every Fluxion crate shares, with no runtime: `fluxion-rx`'s operators build on them, and a
producer that only stamps items or sends into a subject needs nothing else.

```toml
[dependencies]
fluxion-core = "0.8.0"
```

## What it holds

Each item is imported from the file that defines it, e.g. `fluxion_core::stream_item::StreamItem`.

| file | holds |
|---|---|
| `has_timestamp`, `timestamped` | `HasTimestamp`, the timestamp an item carries; `Timestamped`, which adds its inner value |
| `fluxion` | `Fluxion`, the bounds every operator's item meets |
| `stream_item`, `fluxion_error` | `StreamItem<T>`, a value or a `FluxionError`; `FluxionError`'s two variants |
| `fluxion_subject`, `subject_error` | `FluxionSubject<T>`, a hot subject that hands each item to every subscriber |
| `cancellation_token`, `cancelled` | `CancellationToken`, which `fluxion-rx`'s `subscribe` hands each handler |
| `fluxion_mutex` | `FluxionMutex`, the lock operators keep their state behind |
| `maybe_send`, `maybe_sync`, `maybe_send_stream` | `MaybeSend` and `MaybeSync`: `Send` and `Sync` when `multi-threaded` is on |
| `into_stream` | `IntoStream`, what a combining operator takes as its other streams |

Each type's rustdoc on [docs.rs](https://docs.rs/fluxion-core) is its reference.

## Features

| feature | gives |
|---|---|
| `std` (default) | the standard library; `FluxionMutex` on parking_lot |
| `alloc` | `no_std` with an allocator; `FluxionMutex` on spin |
| `multi-threaded` (default) | `Send + Sync` items and subjects, for tokio, smol and async-std |

For Embassy, turn the default features off and `alloc` on.

## A subject

`FluxionSubject` is hot: a subscriber receives the items sent after it subscribes, never the earlier ones. Its
channels are unbounded. `error()` sends the error to every subscriber, then closes the subject; a closed subject
refuses new subscribers. It assigns no timestamps: the items carry their own. The decision is
[ADR-0008](../docs/ADRs/0008-subjects-and-shared-streams.md).

## License

Apache-2.0

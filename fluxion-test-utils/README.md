# fluxion-test-utils

> Part of [Fluxion](../README.md), a reactive streams library for Rust.

Test helpers for Fluxion pipelines: items stamped by a counter, channels that feed a pipeline, and assertions that
wait a bounded time. A dev-dependency:

```toml
[dev-dependencies]
fluxion-test-utils = "0.9.0"
```

## What it holds

Each item is imported from the file that defines it, e.g. `fluxion_test_utils::sequenced::Sequenced`.

| file | holds |
|---|---|
| `sequenced` | `Sequenced<T>`, an item with a `u64` timestamp: `with_timestamp(value, ts)`, or `new(value)` from a global counter |
| `helpers` | `test_channel`, a sender and a stream of `StreamItem::Value`s; `test_channel_with_errors`, which sends `StreamItem`s; `unwrap_value` |
| `test_stream_ext` | `TestStreamExt` on any `Stream + Unpin`: `unwrap_next`, `unwrap_all`, `assert_no_element_emitted` and `assert_ended`, each with a timeout in milliseconds |
| `test_receiver_ext` | `TestReceiverExt` on a futures `UnboundedReceiver`: `recv_timeout` and `assert_no_recv` |
| `error_injecting_stream` | `ErrorInjectingStream`, which wraps a stream's items as values and injects an error at a given position |
| `test_data`, `person`, `animal`, `plant`, `data_variant` | `TestData`, fixtures of three kinds with ordered fields: `TestData::person_alice()` and the rest |
| `test_wrapper` | `TestWrapper<T>`, a value with a timestamp, for tests that need a second item type |

`Sequenced` is for tests and examples. A time operator's items carry the runtime's own instant instead:
`InstantTimestamped`, in `fluxion-rx` -- see [the runtimes guide](../docs/guides/runtimes.md).

Each item's rustdoc on [docs.rs](https://docs.rs/fluxion-test-utils) is its reference.

## License

Apache-2.0

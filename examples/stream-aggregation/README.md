# Stream aggregation

> Part of [Fluxion](../../README.md), a reactive streams library for Rust.

Three producers emit their own timestamped events: sensor readings, metrics and system events. An aggregator folds
the three streams into one and a consumer prints the result. The example stops after five seconds, or at Ctrl+C.

## The pipeline

`src/aggregator/aggregation_task.rs`:

```rust
sensor_stream
    .combine_latest(vec![metrics_stream, events_stream], |_| true)
    .map_ordered(create_aggregated_event)
    .filter_ordered(|agg| agg.temperature.is_some_and(|t| (150..=300).contains(&t)))
    .subscribe_latest(handler, |_| {}, Some(cancel_token))
```

- Each producer's channel becomes a stream of one event type through `into_fluxion_stream_map`.
- `combine_latest` emits the latest event of each stream once all three have one, ordered by the events' own
  timestamps.
- `map_ordered` builds an `AggregatedEvent`; `filter_ordered` keeps readings between 15.0 and 30.0 °C.
- `subscribe_latest` hands the newest event to the consumer, dropping any that arrive while it is busy.
- A `CancellationToken` stops the producers, the aggregator and the consumer.

## Running it

From this directory:

```bash
cargo run --release
```

`cargo xtask examples`, at the repository root, builds and runs it with the other examples; `just stage2` runs that.

## License

Apache-2.0

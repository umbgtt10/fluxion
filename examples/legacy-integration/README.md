# Legacy integration

> Part of [Fluxion](../../README.md), a reactive streams library for Rust.

Three simulated legacy sources with no timestamps of their own -- a database of users every 3 s, a message queue of
orders every 2 s, a file watcher of inventory lines every 4 s -- are stamped where they enter the pipeline and folded
into one repository. The example stops after 20 seconds, or at Ctrl+C.

## Stamping at the boundary

Each adapter wraps its source's records in a `UnifiedEvent` and a `TimestampedEvent`
(`src/domain/timestamped_event.rs`), stamped from a counter shared by all three. That is how a source without
timestamps joins an ordered pipeline: the stamp is taken where the event enters, and the operators order by it.

## Folding into a repository

`src/domain/repository.rs` merges the three streams with `merge_with`, each updating its part of the repository:

```rust
MergedStream::seed::<TimestampedEvent>(initial_state)
    .merge_with(user_stream.map(StreamItem::Value), |event, repo| {
        if let UnifiedEvent::UserAdded(user) = &event {
            repo.users.insert(user.id, user.clone());
        }
        event
    })
    .merge_with(order_stream.map(StreamItem::Value), /* orders */)
    .merge_with(inventory_stream.map(StreamItem::Value), /* inventory */)
    .into_stream()
```

`src/processing/` consumes the merged stream with `subscribe` and prints each event.

## Layout

```
src/
├── main.rs              starts the sources, the adapters and the processing
├── legacy/              database.rs, message_queue.rs, file_watcher.rs: the simulated sources
├── adapters/            user_adapter.rs, order_adapter.rs, inventory_adapter.rs: wrap and stamp
├── domain/              models.rs, events.rs, timestamped_event.rs, repository.rs
└── processing/          event_processor.rs, event_handler.rs: the consumer
```

## Running it

From this directory:

```bash
cargo run --release
```

`cargo xtask examples`, at the repository root, builds and runs it with the other examples; `just stage2` runs that.

## License

Apache-2.0

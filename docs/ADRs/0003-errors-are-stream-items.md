# ADR-0003: Errors are stream items

- Status: Accepted
- Decided: 0.2.0, recorded 2026-12-16

## Context

A stream's item can fail. A failure can end the stream, or travel down it like data.

## Decision

- Every operator's item is `StreamItem<T>`: `Value(T)` or `Error(FluxionError)`.
- Operators pass an error on and keep going; `on_error` handles errors.
- `FluxionError` is a closed enum: `StreamProcessingError { context }` and `TimeoutError { context }`. It is `Clone`
  and needs no `std`.
- An error ends a stream only where the operator says so:
  - `share` ends at the first error;
  - `partition` sends the first error to both of its streams, then ends both;
  - `timeout` ends after emitting its own `TimeoutError`;
  - a subject's `error()` sends the error to every subscriber, then closes.
- `subscribe` hands every item, an error too, to its handler; its error callback receives the errors the handler
  returns, and it goes on.
- `window_by_count` drops the partial window on an error. `take_items` and `skip_items` count errors as items.

## Consequences

- One bad item does not end a pipeline.
- Each operator documents what it does with an error.
- `StreamItem::unwrap`, `expect` and `timestamp` panic on an error.

## Alternatives

- **`Result<T, E>` items**: `Result` carries no timestamp, so an error could not take part in the ordering of
  ADR-0001. `StreamItem` gives the error its own place: before every value.

## Evidence

- `fluxion-core/src/stream_item.rs`, `fluxion_error.rs`, `fluxion_subject.rs`
- `fluxion/src/stream/share/fluxion_shared.rs`, `fluxion/src/stream/partition/partition_ext.rs`,
  `fluxion/src/time/timeout/timeout_stream.rs`
- `fluxion/src/stream/window_by_count/window_by_count_ext.rs`, `fluxion/src/exec/subscribe/subscribe_ext.rs`

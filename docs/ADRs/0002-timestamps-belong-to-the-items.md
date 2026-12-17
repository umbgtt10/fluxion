# ADR-0002: Timestamps belong to the items

- Status: Accepted
- Decided: 0.1.0 (`Timestamped`), 0.2.2 (`HasTimestamp` beside it), recorded 2026-12-16

## Context

Ordering (ADR-0001) and the time operators need a timestamp on every item. Either the library stamps items as they
arrive, or the items carry their own.

## Decision

An item carries its own timestamp, set where it enters the pipeline; fluxion never assigns one.

- `HasTimestamp` gives the timestamp, `Ord + Copy`.
- `Timestamped` adds the inner value: `Inner`, `with_timestamp` and `into_inner`.
- `Fluxion` bundles the bounds every operator needs: `Timestamped + Clone + Ord + Debug + Unpin + 'static`, with
  `MaybeSend` and `MaybeSync` (ADR-0005).
- A domain type implements the traits itself, or is wrapped. `fluxion-test-utils`' `Sequenced<T>` stamps from a
  global counter, for tests.
- The time operators need the runtime's clock: their items' timestamp is `DefaultRuntime::Instant`, which
  `InstantTimestamped<T, R>` provides. They time their windows on that runtime's timer from each item's arrival; none
  reads an item's timestamp.
- An operator that emits a new item stamps it with the timestamp of the item that caused the emission; each
  operator's rustdoc states its rule.

## Consequences

- Ordering follows event time, not arrival time, and replays and tests are deterministic.
- The producer must stamp: a stream of bare values needs a wrapper first.
- `HasTimestamp::Timestamp` is bound by `MaybeSend + MaybeSync` (ADR-0005), so a single-threaded build accepts a
  timestamp that is not `Send`.

## Alternatives

- **Arrival timestamps assigned by the library**: no producer work, but order would follow arrival and tests would
  depend on scheduling.

## Evidence

- `fluxion-core/src/has_timestamp.rs`, `timestamped.rs`, `fluxion.rs`
- `fluxion-test-utils/src/sequenced.rs`, `fluxion/src/time/instant_timestamped.rs`

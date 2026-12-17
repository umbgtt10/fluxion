# ADR-0008: Subjects and shared streams

- Status: Accepted
- Decided: 0.6.0, recorded 2026-12-16

## Context

Pushing values into a pipeline by hand, and feeding one source to several consumers, both need a multicast source.

## Decision

- **`FluxionSubject<T>`.** It lives in `fluxion-core` behind `alloc`.
  - It is hot: a subscriber sees only what is sent after it subscribes.
  - It is multicast: each subscriber has its own unbounded channel, and each item is cloned to every subscriber, so
    `T: Clone`.
  - It assigns no timestamps: the caller sends items already stamped (ADR-0002).
  - Subscribing after `close` returns `SubjectError::Closed`. A subscriber that has gone is dropped on the next send.
  - `error()` sends the error, then closes.
- **`share()`.** It returns `FluxionShared`, a spawned task forwarding one source to a subject. The task starts
  reading at the first subscription, so the first subscriber misses nothing; it ends at the source's first error, and
  is not available under Embassy (ADR-0004).

## Consequences

- Slow subscribers are never dropped and their queues grow.
- Bounded and dropping policies, and replay or behaviour subjects, are not provided.

## Alternatives

The 2025 study, now in `docs/history/SUBJECT_DESIGN_CONSIDERATIONS.md`, also weighed:

- **Library-assigned timestamps**: rejected by ADR-0002.
- **`tokio::broadcast`**: tied to one runtime.
- **Bounded, dropping, replay and behaviour subjects**: deferred.

## Evidence

- `fluxion-core/src/fluxion_subject.rs`, `subject_error.rs`
- `fluxion/src/stream/share/`

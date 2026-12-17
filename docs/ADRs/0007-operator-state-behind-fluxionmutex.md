# ADR-0007: Operator state behind `FluxionMutex`

- Status: Accepted; to be superseded by ADR-0017 if that is accepted
- Decided: 2026-12-16 (0.9.0, S7e9)

## Context

An operator whose state is reached from more than one stream or task -- `combine_latest`'s latest values, a
subject's subscribers -- needs a lock, with and without `std`.

## Decision

`fluxion_core::fluxion_mutex::FluxionMutex<T>` is one type wrapping parking_lot's mutex with `std` and spin's without.
It has `new`, and `lock`, which returns a guard that dereferences to the value. Neither lock poisons, so `lock` cannot
fail.

## Consequences

- Operators lock without error handling.
- The choice of lock follows `std`, not the runtime.

## Alternatives

- **A module of two `pub use` lines** picking one lock (0.8.0): a re-export shim, which ADR-0011 rules out.
- **The runtime's `Mutex`**: proposed in ADR-0017.

## Evidence

- `fluxion-core/src/fluxion_mutex.rs`

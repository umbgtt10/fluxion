# ADR-0017: Locking, spawning and channels in `Runtime`

- Status: Proposed, for 0.11
- Proposed: 2026-01 (`FUTURE_ARCHITECTURE.md`), recorded 2026-12-16

## Context

The operators lock with `FluxionMutex` (ADR-0007), spawn with `FluxionTask`, and create their channels with
`async-channel`. Each choice is fixed by features rather than by the runtime. `Runtime` already names a `Mutex`, but no
operator uses it.

## Proposal

Move the mutex, task spawning and channel creation into `Runtime`, in three phases:

1. The operators lock through `Runtime::Mutex`.
2. They spawn through `Runtime`.
3. Channels are created through `Runtime`.

A runtime could then supply its own primitives, such as Embassy's mutex and channels. The operators that spawn could
also run under Embassy where the runtime allows it.

Phase 1 was targeted at 0.9.0 and was not done. The owner moved it to 0.11 (2026-12-16).

## Before acceptance

- The draft put `compile_error!` inside Embassy's `spawn`. That fails every Embassy build, not only the call sites.
- The draft required `Send` on `spawn`'s future, which WASM cannot provide.

## Evidence

- `docs/history/FUTURE_ARCHITECTURE.md`, `fluxion/src/runtime/runtime.rs`, `fluxion/src/runtime/mutex_like.rs`

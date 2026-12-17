# ADR-0004: One library, runtimes chosen by feature

- Status: Accepted
- Decided: 0.6.2 to 0.6.13, recorded 2026-12-16

## Context

fluxion runs on tokio, smol, async-std, WASM and Embassy. The time operators need a timer and a clock, and some
operators spawn tasks.

## Decision

- **Features.** `fluxion-rx` has one additive feature per runtime: `runtime-tokio` (the default), `runtime-smol`,
  `runtime-async-std`, `runtime-wasm` and `runtime-embassy`.
- **The `Runtime` trait.** It names a runtime's `Timer`, `Instant` and `Mutex`. Each runtime's adapter is a folder of
  `fluxion_rx::runtime::impls`.
- **`DefaultRuntime`** is chosen by precedence: tokio (not on `wasm32`), then smol, async-std, Embassy and WASM (on
  `wasm32` only: elsewhere `runtime-wasm` builds but brings no runtime).
- **Spawning.** `FluxionTask` spawns on the selected runtime with a `CancellationToken`, and cancels it on drop.
- **Embassy.** A library cannot spawn under Embassy, so `partition`, `share` and `subscribe_latest` are compiled
  out there.
- **The check.** `cargo xtask feature-gating` checks that each runtime exposes its operators and only those, and
  that `runtime-wasm` builds off `wasm32`.
- `fluxion-core` names no runtime (ADR-0005).

## Consequences

- One operator implementation serves every runtime.
- Turning on two runtimes is allowed; the precedence decides which one the time operators use.
- 26 of the 29 operators run under Embassy.

## Alternatives

- **A crate per runtime**, or a copy of each operator per runtime: rejected for the duplication.
- **Moving locking, spawning and channels into `Runtime`**: proposed in ADR-0017.

## Evidence

- `fluxion/Cargo.toml` (features), `fluxion/src/time/default_runtime.rs`, `fluxion/src/runtime/`
- `fluxion/src/stream/mod.rs`, `fluxion/src/exec/mod.rs` (the Embassy gates)
- `xtask/src/feature_gating/`

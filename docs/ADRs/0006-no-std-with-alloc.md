# ADR-0006: `no_std` with `alloc`

- Status: Accepted
- Decided: 0.6.9 to 0.6.13, recorded 2026-12-16

## Context

Embassy targets microcontrollers without an operating system. They have a heap, but no `std`.

## Decision

- `fluxion-core` and `fluxion-rx` are `no_std` unless their `std` feature is on, and `std` implies `alloc`.
- Without `std`, `fluxion-rx` builds with `alloc` and `runtime-embassy`.
- `fluxion-test-utils` needs `std`.

## Consequences

- The operators use `alloc` collections and `core` only, and the locks are spin's without `std` (ADR-0007).
- Stage 1 builds `fluxion-core` for `thumbv7em-none-eabihf`. Stage 2 runs the embassy-sensors example on a Cortex-M4
  under QEMU (ADR-0013).

## Evidence

- `fluxion-core/src/lib.rs`, `fluxion/src/lib.rs`, both `Cargo.toml`s
- `justfile` (`builds`), `examples/embassy-sensors`

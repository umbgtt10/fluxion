# ADR-0015: Dependencies and the toolchain

- Status: Accepted
- Decided: 2026-12-15 (0.9.0, S8)

## Context

Dependencies drift, and an upgrade can break a runtime that the tests on the developer's machine do not cover.

## Decision

- **Dependencies move in ripe4rust rounds** (`just ripe`). Each upgrade unit is a commit of its own, with
  `just stage1` and `just stage2` green.
- **The toolchain is pinned** in `rust-toolchain.toml` (1.100.1, with the embedded and WASM targets). The Embassy
  tests run on a dated nightly, named once in the justfile (`nightly`), which CI installs; moving it is a commit
  of its own.
- **The oldest supported compiler is Rust 1.95**, the one parking_lot 0.13 needs: the three crates declare
  `rust-version = "1.95"`. It was checked by hand, every feature set built on 1.95; no gate checks it yet.
- **async-std is kept.** It is discontinued, and cargo-deny accepts its two advisories, RUSTSEC-2025-0052 and
  RUSTSEC-2026-0441, with their reasons until the runtime goes.

## Consequences

- A compiler or dependency upgrade is a reviewable unit.
- Dropping `runtime-async-std` drops both accepted advisories.

## Evidence

- `Cargo.toml` (`[workspace.metadata.ripe4rust]`), `rust-toolchain.toml`, `justfile` (`nightly`), `deny.toml`

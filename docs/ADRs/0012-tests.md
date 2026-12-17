# ADR-0012: Tests: integration only, mirrored, timeless, under every runtime

- Status: Accepted
- Decided: 2026-12-15 to 2026-12-16 (0.9.0, S6 to S7d)

## Context

The operators must behave the same under five runtimes, and tests that sleep are slow and flaky.

## Decision

- **Integration tests only.** Each crate has one test target, `tests/all_tests.rs`, and there is no
  `#[cfg(test)]` in the sources.
- **Mirrored files.** One test file per source file, at the mirrored path, named `<file>_tests.rs`.
- **Shape.** Tests follow Arrange, Act, Assert, and are named `<method>_<description>_<outcome>`.
- **Timeless.** No test sleeps or reads a clock: tests yield instead, or drive a virtual clock (tokio's paused
  clock, Embassy's mock driver). The few that cannot are recorded in shuck4rust's baseline.
- **Timestamps** in tests come from `Sequenced`.
- **The runtime matrix**, all in stage 1:
  - the four std runtimes together;
  - smol alone, and async-std alone, each spawning on its own executor;
  - Embassy on nightly, one thread;
  - WASM under Node.js.
- **The docs.** The README's and the guides' Rust blocks are doc tests (ADR-0016).
- **The examples** run in stage 2.

## Consequences

- A test runs where its runtime's feature is on, and fails the same way everywhere.

## Evidence

- `justfile` (`tests`, `runtimes`, `wasm`), `shuck4rust-baseline.json`, `docs/history/PLAN-0.9.0.md` (S7b, S7d)

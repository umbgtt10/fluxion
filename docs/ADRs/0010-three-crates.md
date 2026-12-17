# ADR-0010: Three crates

- Status: Accepted
- Decided: 2026-12-15 (0.9.0, S6)

## Context

0.8.0 shipped eight crates. They were:

- `fluxion-core`, `fluxion-stream`, `fluxion-stream-time`, `fluxion-exec`, `fluxion-ordered-merge` and
  `fluxion-runtime`;
- a facade, `fluxion-rx`, re-exporting the others;
- `fluxion-test-utils`.

They had two ordered merges, versions released in step, and a facade that held no code of its own.

## Decision

Three crates:

- **`fluxion-core`**: the traits, `StreamItem`, `FluxionError`, the subject and the mutex. It names no runtime.
- **`fluxion-rx`**, in the folder `fluxion/`: the library. `stream`, `time`, `exec`, `ordered_merge` and `runtime`
  are its modules, and it has one ordered merge.
- **`fluxion-test-utils`**: test fixtures, `Sequenced`, and the stream and channel test extensions.

## Consequences

- One version and one dependency for users.
- The modules' boundaries are kept by the path policy (ADR-0011), not by crates.
- The retired crates get final versions on crates.io that point to `fluxion-rx` (0.9.0 release).

## Alternatives

- **Keep eight crates.**
- **Fold only `ordered-merge` and `stream-time` into `stream`.**

## Evidence

- `Cargo.toml` (members), `docs/history/PLAN-0.9.0.md` (S6)

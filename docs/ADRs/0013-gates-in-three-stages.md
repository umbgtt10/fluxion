# ADR-0013: Gates in three stages, baselines that only shrink

- Status: Accepted
- Decided: 2026-12-15 (0.9.0, S3), examples added 2026-12-16 (S11)

## Context

Until 0.8.0 the checks lived in ten PowerShell scripts and a CI workflow that disagreed with them.

## Decision

The same commands run locally and in CI, on every operating system:

- **`just stage1`: every build and test.**
  - Formatting and the feature gating.
  - The `no_std`, embedded, release, bench and doc builds.
  - clippy on every target.
  - The tests under every runtime, the doc tests, and WASM under Node.js.
- **`just stage2`: `cargo xtask stage2`.**
  - Every example run (`cargo xtask examples`).
  - The house tools against their baselines: stern4rust, grout4rust, shuck4rust, dry4rust, crap4rust, twin4rust
    and iceberg4rust.
  - cargo-shear and cargo-deny.
- **`just stage3`: the benchmarks**, on demand (ADR-0014).

A baseline only shrinks: an entry removed is admitted, an entry added is not. CI runs stage 1 on Linux, Windows and
macOS, and stage 2 on Linux.

## Consequences

- A change is done when stage 1 and stage 2 are green.
- The xtask is itself held to the house rules, and tested through a `CommandRunner` fake.

## Alternatives

The options weighed in `docs/history/CI_AUTOMATION_OPTIONS.md`, and the PowerShell scripts, now in
`docs/history/ci/`.

## Evidence

- `justfile`, `xtask/`, `.github/workflows/ci.yml`

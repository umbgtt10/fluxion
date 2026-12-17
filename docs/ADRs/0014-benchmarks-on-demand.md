# ADR-0014: Benchmarks on demand

- Status: Accepted
- Decided: 2026-12-15 (0.9.0, S9)

## Context

A daily workflow committed each benchmark run's reports back to `main` and `gh-pages`. In a year the repository
grew to 4.5 GB, of which the code was about 8.5 MB.

## Decision

The benchmarks run only when asked:

- locally, `just stage3`;
- on GitHub, the Benchmarks workflow (`workflow_dispatch`).

A run is compared with the last published report and fails on a slowdown above 10%. It publishes its report to
`gh-pages` as a single commit (`force_orphan`). Nothing is committed to `main`.

## Consequences

- The repository stays small.
- History was rewritten once to remove the reports (2026-12-16).
- Regressions are caught when someone runs the benchmarks, not daily.

## Evidence

- `.github/workflows/bench.yml`, `justfile` (`stage3`), `docs/history/PLAN-0.9.0.md` (S9)

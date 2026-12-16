# ADR-0009: Ordered operators only

- Status: Accepted
- Decided: 0.4.0 (2025-11-28), recorded 2026-12-16

## Context

Merging by order (ADR-0001) costs a comparison per item. An unordered twin of every operator was considered for
speed.

## Decision

fluxion has one API, ordered. A proof of concept was benchmarked over 36 scenarios per comparison. The merge
primitive alone was 10 to 43% faster unordered, but whole operators differed by 0 to 5%, because their shared state
dominated. That did not justify maintaining two APIs.

Arrival order is available through `futures::stream::select`. The `_ordered` suffix on `map_ordered`,
`filter_ordered` and `scan_ordered` keeps their names apart from `StreamExt`'s.

## Consequences

- One implementation per operator.
- A user who wants arrival order composes with `futures` directly.

## Alternatives

The 2025 study, `docs/history/UNORDERED_API_STRATEGY.md`, weighed:

- **Feature flags**;
- **a strategy type parameter**;
- **separate traits, suffixes or crates**.

## Evidence

- `CHANGELOG.md`, 0.4.0 "Decision"
- `docs/history/assessments/ORDERED-MERGE-VS-SELECT-ALL-PERFORMANCE-COMPARISON.md`

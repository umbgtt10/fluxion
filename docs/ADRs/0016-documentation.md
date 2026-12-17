# ADR-0016: Documentation: the rustdoc is the reference, every Rust block compiles

- Status: Accepted
- Decided: 2026-12-16

## Context

Until 0.9.0 the operator reference existed four times: two module guides, an operator summary and the rustdoc. Only
the README compiled, and most other examples had drifted from the API.

## Decision

Each kind of fact has one home:

- **The reference is the rustdoc.** Each operator's documentation states its behaviour, what it does with an error,
  the timestamp it emits, the runtimes it runs on, and one doc-tested example.
- **The why is an ADR**, in `docs/ADRs/`.
- **The how-to is a guide**, in `docs/guides/`, and short.
- **The README is the front page**: what fluxion is, how to start, and links to the rest.

Every Rust block in the README and the guides is a doc test of `fluxion-rx`, run in stage 1. Retired text moves
verbatim to `docs/history`.

## Consequences

- A change to an operator updates its rustdoc in the same commit, and drift in the docs fails stage 1.
- The README keeps an operator index that links to docs.rs.

## Evidence

- `fluxion/src/readme.rs`, `fluxion/src/guides.rs`, `docs/history/PLAN-DOCS.md`

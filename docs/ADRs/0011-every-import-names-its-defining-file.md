# ADR-0011: Every import names its defining file

- Status: Accepted
- Decided: 2026-12-16 (0.9.0, S7c)

## Context

0.8.0 exposed items through re-exports: the crate roots, a facade and two preludes. A path told nothing about where an
item lived, and each move had to be mirrored in the re-exports.

## Decision

There are no re-exports and no prelude. A `lib.rs` or `mod.rs` declares modules and nothing else, and every `use`
names the file that defines the item. For example:
`fluxion_rx::stream::combine_latest::combine_latest_ext::CombineLatestExt`.

## Consequences

- Paths are long, and they are true: a path is the file.
- stern4rust's `module-registry` rule enforces this on `lib.rs` and `mod.rs`. Review catches any other file made of
  `pub use` lines.

## Alternatives

- **Keep one prelude** of the operator traits.
- **Keep today's paths for 0.9.0.**

## Evidence

- `CLAUDE.md` ("No re-export shims"), `docs/history/PLAN-0.9.0.md` (S7c), `stern4rust.toml`

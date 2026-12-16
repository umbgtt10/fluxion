# Fluxion Roadmap

Where fluxion goes after 0.9.0. Released work is in the [CHANGELOG](CHANGELOG.md); the roadmap as it stood until
0.8.0, with every past release and the ideas beyond 1.0, is in
[docs/history/ROADMAP-to-0.8.0.md](docs/history/ROADMAP-to-0.8.0.md).

## 0.9.0: the consolidation

Three crates instead of eight (ADR-0010), one definition per operator (ADR-0005), every import naming its defining file
(ADR-0011), the gates as `just stage1`, `just stage2` and `just stage3` (ADR-0013), and documentation that compiles
(ADR-0016). The decisions are in [docs/ADRs](docs/ADRs/README.md).

## Next

- **The runtime abstraction, for 0.11.** Locking, spawning and channels move into `Runtime`, in three phases:
  [ADR-0017](docs/ADRs/0017-locking-spawning-and-channels-in-runtime.md), still Proposed.
- **Operators.** fluxion has 29. The candidates, as the operators roadmap left them:

  | status | operators |
  |---|---|
  | considering | `buffer`, `window`, `take_until`, `reduce` |
  | research | `retry`, `group_by`, `zip`, `race`, `finalize`, `first` / `last` |
  | deferred | `merge_map`, `switch_map`, `concat_map` |

- **async-std** stays until the owner decides otherwise; dropping it drops the two advisories `deny.toml` accepts
  (ADR-0015).

## Adding an operator

An operator joins fluxion when it meets all of these:

- it solves a common problem;
- it cannot easily be composed from the operators there are;
- its semantics are clear, including what it does with an error and which timestamp it emits;
- it respects the ordering of ADR-0001;
- it meets the documentation and test standards.

Open an issue with the proposed semantics first. The operator then comes with its mirrored tests (ADR-0012), its
rustdoc reference (ADR-0016), and `just stage1` and `just stage2` green.

## Toward 1.0

Done:

- The error model: `StreamItem`, `on_error`, and an `# Errors` section on every operator (ADR-0003).
- CI on Linux, Windows and macOS; the supply chain checked by cargo-deny.
- The CHANGELOG, CONTRIBUTING, the code of conduct; releases on crates.io, docs on docs.rs.

Open:

- **API stability**: a review of the trait bounds and the names before freezing them.
- **Validation**: projects using fluxion, high-volume and long-running stress tests.
- **Tests**: property-based tests of the ordering guarantee; fuzzing of the merge.
- **Toolchain**: a minimum supported Rust version, stated and tested.
- **Community**: issue and pull-request templates.

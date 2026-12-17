# Architecture Decision Records

Each record holds one decision fluxion lives by: its context, the decision, its consequences, the alternatives and
where the code shows it. A record is never renumbered or deleted. One that is superseded keeps its file and names its
successor.

| ADR | decision | status |
|---|---|---|
| [0001](0001-ordering-by-a-one-slot-merge.md) | Ordering by a one-slot merge | Accepted |
| [0002](0002-timestamps-belong-to-the-items.md) | Timestamps belong to the items | Accepted |
| [0003](0003-errors-are-stream-items.md) | Errors are stream items | Accepted |
| [0004](0004-runtimes-chosen-by-feature.md) | One library, runtimes chosen by feature | Accepted |
| [0005](0005-thread-safety-through-maybesend.md) | Thread-safety bounds through `MaybeSend` and `MaybeSync` | Accepted |
| [0006](0006-no-std-with-alloc.md) | `no_std` with `alloc` | Accepted |
| [0007](0007-operator-state-behind-fluxionmutex.md) | Operator state behind `FluxionMutex` | Accepted; to be superseded by ADR-0017 if that is accepted |
| [0008](0008-subjects-and-shared-streams.md) | Subjects and shared streams | Accepted |
| [0009](0009-ordered-operators-only.md) | Ordered operators only | Accepted |
| [0010](0010-three-crates.md) | Three crates | Accepted |
| [0011](0011-every-import-names-its-defining-file.md) | Every import names its defining file | Accepted |
| [0012](0012-tests.md) | Tests: integration only, mirrored, timeless, under every runtime | Accepted |
| [0013](0013-gates-in-three-stages.md) | Gates in three stages, baselines that only shrink | Accepted |
| [0014](0014-benchmarks-on-demand.md) | Benchmarks on demand | Accepted |
| [0015](0015-dependencies-and-toolchain.md) | Dependencies and the toolchain | Accepted |
| [0016](0016-documentation.md) | Documentation: the rustdoc is the reference, every Rust block compiles | Accepted |
| [0017](0017-locking-spawning-and-channels-in-runtime.md) | Locking, spawning and channels in `Runtime` | Proposed, for 0.11 |

A new record takes the next number, and the template's sections: Status, Context, Decision, Consequences,
Alternatives, Evidence.

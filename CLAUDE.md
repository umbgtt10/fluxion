# Fluxion

## Meaning

Fluxion is a Rust reactive streams library with **temporal ordering**: items carry their timestamps, and operators that
combine streams order them by timestamp (ADR-0001). It runs on Tokio (the default), smol, async-std, WASM and Embassy
(`no_std` + `alloc`), with no `unsafe` code. Every decision it lives by is an ADR in `docs/ADRs/`; read the one that
touches a change before making it.

The crates are published on crates.io. Nothing is published, tagged or version-bumped without the owner's explicit go.

## Quality Gates

### Mandatory after every change

Run:

`just stage1`
`just stage2`

If either gate is not green, the work is not complete. CI runs the same two commands.

**Stage 1 is every test and every build check**: formatting, clippy, the `no_std` and embedded builds, the docs, the
feature gating (`cargo xtask feature-gating`: each runtime exposes its operators and only those, and `runtime-wasm`
builds off `wasm32`), and the tests under
each runtime -- the four std runtimes, fluxion-core without `multi-threaded`, Embassy on nightly,
WASM under Node.js -- with the doc tests (ADR-0013). The PowerShell scripts the stages replaced are in
`docs/history/ci/`; none of their checks was dropped.

**Stage 2 is `cargo xtask stage2`**: every example run, then the house tools against their baselines, so it fails only
on what a change adds.

| gate | asks |
|---|---|
| examples (`cargo xtask examples`) | does every example build and run to its end: stream-aggregation and legacy-integration on the host, embassy-sensors on the Cortex-M4F under QEMU (`qemu-system-arm`), the WASM dashboard built for `wasm32` |
| `cargo stern4rust` | do the house coding rules of shape and style hold |
| `cargo grout4rust` | do the house design rules hold |
| `cargo shuck4rust` | do the house test rules hold |
| `cargo dry4rust` | did this change add duplicated code |
| `cargo crap4rust` | is any function complex and untested |
| `cargo twin4rust` | does every xtask source file have a mirrored test file |
| `cargo iceberg4rust` | is any file's private implementation risk too high |
| `cargo shear` | is any dependency unused or misplaced |
| `cargo deny` | do the dependencies carry an advisory, a refused licence or a foreign source |

A baseline only shrinks: an entry removed is admitted, one added is not.

**Stage 3 is the benchmarks**, on demand only (`just stage3`); nothing commits their results back.

Dependencies move in ripe4rust rounds (`just ripe`), each unit under the gates and in a commit of its own.

`cargo install just cargo-nextest wasm-pack cargo-llvm-cov`
`cargo install cargo-stern4rust cargo-grout4rust cargo-shuck4rust cargo-dry4rust cargo-crap4rust cargo-twin4rust cargo-iceberg4rust cargo-ripe4rust`
`cargo install --locked cargo-shear`
`cargo install --locked cargo-deny --version 0.20.2`
Node.js (the WASM tests), QEMU's `qemu-system-arm` (embassy-sensors), and the nightly the justfile names (Embassy):
`rustup toolchain install "$(just --evaluate nightly)" --profile minimal`.

## Architecture

| crate | holds |
|---|---|
| `fluxion-core` | the traits (`HasTimestamp`, `Timestamped`), `StreamItem`, `FluxionError`, subjects, `FluxionMutex`; no runtime: features `std`, `alloc`, and `multi-threaded`, which asks `Send + Sync` |
| `fluxion-rx` | the library, by module: `stream` (the operators: `combine_latest`, `ordered_merge`, ...), `time` (debounce, throttle, delay, sample, timeout), `exec` (`subscribe`, `subscribe_latest`), `runtime` (the runtime abstraction and `FluxionTask`, which spawns on it), `ordered_merge` (a generic ordered merge) |
| `fluxion-test-utils` | `Sequenced<T>` and the test fixtures |

`retired-crates/` holds the last release, 0.9.0, of each crate fluxion ended: no code, a page saying where the code
went, and a `compile_error!` saying the same. Each is a package outside the workspace, published once with
`cargo publish --no-verify`; no gate builds it.

Its tests are one target, `fluxion/tests/all_tests.rs`, a folder a module. One ordered merge,
`ordered_merge::indexed_ordered_merge::IndexedOrderedMerge`, under both `ordered_merge`'s `OrderedMerge` and the stream
operators' `ordered_merge`.

### HasTimestamp and Timestamped

- `HasTimestamp`: read-only timestamp access, for ordering.
- `Timestamped`: extends it with `type Inner` and construction, for wrapper types.

### StreamItem, not Result

Operators never use `Result`: an item is `StreamItem::Value(T)` or `StreamItem::Error(FluxionError)`. Errors flow
through a stream like data, with no short-circuit, and `.on_error()` handles them.

### Temporal ordering

Operators that combine streams merge them through the ordered merge (ADR-0001): one item held per stream, the smallest
ready one first, never waiting for a stream that is pending. Order holds among the items ready together, not globally.

### Runtimes

Tokio is the default. The others are features: `runtime-smol`, `runtime-async-std` (unmaintained upstream,
RUSTSEC-2025-0052; kept for now), `runtime-wasm`, `runtime-embassy`. Under Embassy, `partition`, `share` and
`subscribe_latest` are absent: they spawn tasks. The tokio, smol and async-std runtimes switch on `fluxion-core`'s
`multi-threaded`.

### Documentation (ADR-0016)

| kind | home |
|---|---|
| what an operator or type does: behaviour, errors, emitted timestamp, runtimes, a runnable example | its rustdoc, on the trait method for an operator |
| why fluxion is built the way it is | an ADR in `docs/ADRs/`, numbered, never renumbered or deleted |
| how to use it across operators | a guide in `docs/guides/`, short |
| what fluxion is and how to start | `README.md`, the crates.io page of `fluxion-rx` |
| what changed | `CHANGELOG.md` |

Every Rust block in the README and the guides is a doc test of `fluxion-rx`: `fluxion/src/readme.rs` and
`fluxion/src/guides.rs` include them under `cfg(doctest)` alone. A change to an operator updates its rustdoc in the same
commit. Retired text moves verbatim to `docs/history/`.

## Strict Rules

### Test preservation

**NEVER remove a test without explicitly asking the user first.**

If a code change makes a test fail, update the assertion to the new correct behaviour -- do not delete the test. The
only acceptable reason to delete one is an exact duplicate of another covering the same contract, and even then ask.

### Assertion integrity

**NEVER relax a test assertion without explicitly asking the user first.** Relaxing means replacing a specific
assertion by a weaker one (`assert_eq!(x, 1)` to `assert!(x >= 0)`). If a change makes an assertion wrong, understand
why and update it to the new specific value.

### No re-export shims

No module whose purpose is to re-export (`pub use other::*`, a file of `pub use` lines only). Every `use` points to the
module that defines the symbol. stern4rust's `module-registry` holds `lib.rs` and `mod.rs` to it; any other file of
`pub use` lines is review's to catch, as `fluxion_mutex.rs` was in S7e9.

### No unsafe, no unwrap

No `unsafe` code. No `.unwrap()`: the `?` operator or explicit handling.

## Orthogonality and cognitive complexity

- prefer extracting behaviour behind traits, so pieces can be tested and swapped independently
- prefer small, focused methods with one responsibility over large ones with many branches
- prefer named structs with methods over free functions on external state
- when crap4rust flags a function, reduce it by extracting internal structs with methods and adding coverage, not by
  extracting free helper functions
- never increase cognitive complexity to pass a test; fix the root cause
- constructors depend on traits; all dependencies are injected through the single constructor and stored

## Coding standards

- every `.rs` file carries the four-line header of `docs/header.txt`
- one struct per file
- `use` imports, no fully qualified paths
- no comments in a code body; every public item carries docs -- a summary, the behaviour it guarantees, a runnable
  `# Examples` block, `# Errors` / `# Panics` where they apply
- no `&mut` input parameters; return values instead (`&mut self` is fine)
- `pub mod` only in `mod.rs` and `lib.rs`

## Tests

- integration tests only, under each crate's `tests/`, one test file per source file, named `<file>_tests.rs`
- in `all_tests.rs`, test files referenced one by one, without `#[path = ...]`
- test names: `<method>_<description>_<outcome>`, `<method>` the function called in Act
- `// Arrange`, `// Act`, `// Assert`; `// Arrange & Act` or `// Act & Assert` where two coincide; one Arrange, but
  several Act/Assert pairs are allowed
- no messages in assertions and no other comments: the name and the structure say it
- deterministic timestamps through `Sequenced<T>` from `fluxion-test-utils`; never `sleep` in a test
- `#[tokio::test]` for async tests under the default runtime

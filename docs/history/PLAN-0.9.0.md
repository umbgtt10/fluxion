# Plan: fluxion 0.9.0

The owner's decisions of 2026-12-15, on the assessment of that day:

1. Three crates: `fluxion-core`, `fluxion-rx` (the library) and `fluxion-test-utils`.
2. Most of the history removed, with the automatic benchmark commits that grew it.
3. async-std kept for now.
4. The loose material -- `.vscode`, `.ci`, `assessments`, `.prompts`, the pitch, the donation page -- cleaned up
   into history.
5. Two gates, as `just stage1` and `just stage2`, an xtask behind the second. Stage 1 runs all the tests. Benchmarks
   are published on demand only. Migrating the PowerShell scripts loses no test and no validation.
6. Everything on one branch, `consolidation-0.9.0`, released once as 0.9.0 with the final version -- the release
   itself only on the owner's go.

## The assessment, 2026-12-15

| | |
|---|---|
| tracked files | 13,808, of which 13,199 are criterion output under `benches/baseline/` |
| `.git` | 4.5 GB, grown by the daily `bench.yml` commit-back |
| crates | 8, all published at 0.8.0 (2026-01-13) |
| tests | 986 pass, 1 ignored (`cargo test --workspace`); `fluxion-core`'s alone do not compile (feature unification) |
| stern4rust | 1,785 offences (imported-paths 906, spdx-matches-manifest 455, module-registry 226, paired-test-file 158) |
| grout4rust | 61 |
| shuck4rust | 751 (test-file-structure 426, fixable; arrange-act-assert 258) |
| dry4rust | 49 exact and 36 near-duplicate groups |
| twin4rust | 111 source files without a mirrored test file |
| iceberg4rust | clean |
| cargo-deny | clean |
| cargo-shear | 15 errors, 14 warnings |
| ripe4rust | rust 1.91.1 to 1.100.1, criterion 0.7 to 0.8, spin 0.10 to 0.12: ask |

## Every validation today, and where it goes

Nothing below is dropped: each line names its home under the new gates. Sources: `.ci/*.ps1` and
`.github/workflows/ci.yml`.

| check | today | home |
|---|---|---|
| `cargo fmt --check`, the workspace | ci.ps1, build.ps1, ci.yml | stage 1 |
| `cargo fmt --check`, `examples/wasm-dashboard` | ci.yml | stage 1 |
| feature gating: `fluxion-stream` compiles under tokio, smol, async-std, embassy | test_feature_gating.ps1 | stage 1, `cargo xtask feature-gating` |
| feature gating: each runtime's docs expose its operators, and only those (stream, exec, stream-time; partition/share absent under embassy) | test_feature_gating.ps1 | stage 1, `cargo xtask feature-gating` |
| `no_std`: `--no-default-features --features alloc`, check and build, the workspace | ci.yml | stage 1 |
| `fluxion-core` built for `thumbv7em-none-eabihf`, `alloc` only | ci.yml (embedded job) | stage 1 |
| clippy `-D warnings`, all targets, the four std runtimes | ci.yml, ci.ps1, build.ps1 | stage 1 |
| clippy on `fluxion-runtime`, all targets, the four std runtimes | ci.yml | stage 1 |
| `cargo check` and release build, all features, lib/bins/examples | ci.ps1 | stage 1 |
| benches compile (`cargo bench --no-run`) | ci.ps1 | stage 1 |
| `cargo doc --no-deps`, all features, doc warnings denied | ci.ps1, ci.yml | stage 1 |
| tests, the four std runtimes (nextest) | tokio_tests.ps1, ci.yml | stage 1 |
| doc tests | tokio_tests.ps1, ci.yml | stage 1 |
| tests under smol and under async-std: core, stream, stream-time, exec, each alone | smol_tests.ps1, async_std_tests.ps1, ci.yml | stage 1 |
| tests under embassy (nightly, one thread): core, stream, stream-time; runtime built for embassy | embassy_tests.ps1, ci.yml | stage 1 |
| WASM tests under Node: core (`--no-default-features`), stream-time (`runtime-wasm`) | wasm_tests.ps1, ci.yml | stage 1 |
| examples run: stream-aggregation, legacy-integration | build.ps1 | stage 1 |
| example run: embassy-sensors under QEMU (Cortex-M4, mps2-an386) | build.ps1 | stage 1 |
| README examples in sync with `fluxion/tests/example*.rs` | sync-readme-examples.ps1 (a generator) | stage 1: since S7d4 the README's blocks are themselves doc tests, run under every runtime the example tests ran under |
| licences, bans, sources | ci.yml (`cargo deny check licenses bans sources`) | stage 2, cargo-deny |
| advisories | ci.ps1, ci.yml (`cargo audit`) | stage 2, cargo-deny's advisories |
| unused dependencies | ci.ps1 (`cargo +nightly udeps`) | stage 2, cargo-shear |
| coverage | ci.yml (llvm-cov to Codecov), coverage-html.ps1 | stage 2, crap4rust; `just coverage` on demand |
| `cargo upgrade -a` then build and test | build.ps1 | ripe4rust rounds (`just ripe`), each unit under the gates |
| benchmarks, compared and committed daily | bench.yml | `just bench` on demand, published only when asked |

New in stage 2: the house rules (stern4rust, grout4rust, shuck4rust), dry4rust, twin4rust and iceberg4rust, each
against a baseline recorded when the gate arrives, so the gate is green from its first day and fails only on what a
change adds.

## Slices

One branch, one revertable commit per slice, stages 1 and 2 green after each from S3 on.

| slice | what |
|---|---|
| S1 | this plan |
| S2 | `CLAUDE.md` from `.github/copilot-instructions.md`, reconciled with the house rules |
| S3 | `justfile` and `xtask`: stage 1 and stage 2 as above, `Cargo.lock` committed, CI running the two stages, benchmarks on demand; `.ci/` retired |
| S4 | the loose material into `docs/history/`; `benches/baseline/` untracked |
| S5 | mechanical cleanup: the SPDX header, imported paths, test order, unused dependencies; baselines shrink |
| S6 | the three crates |
| S7 | what the baselines still hold |
| S8 | dependencies, in ripe4rust rounds |
| S9 | the history rewrite and force push (confirmed by the owner right before) |
| S10 | release 0.9.0 (the owner's go); the README's dependency versions by hand (S7d4) |
| S11 | every example run by `cargo xtask examples`, the first part of `just stage2`; the benchmarks become `just stage3` |

## S3, as built

- Stage 1 (`just stage1`): `format`, `consistency`, `builds`, `lints`, `tests`, `runtimes`, `wasm`, `examples`, each a
  recipe of its own, every check of the table above in them. `cargo xtask readme --check` found the README's examples
  stale since 2026-02-01 (the test files were cleaned up, the script not rerun): it is re-synced, its dependency blocks
  unchanged.
- Stage 2 (`just stage2`): the gates of the table above in `xtask`, the house rules held to `xtask` as well.
  Baselines recorded on 2026-12-15 over the eight library crates: stern4rust 2,240 (the header rule now included),
  grout4rust 61, shuck4rust 751, dry4rust 1 group. `xtask` carries none.
- twin4rust has no baseline: it holds the crates that mirror every file, `fluxion-ordered-merge` and `fluxion-rx`, and
  a crate joins the list when its tests are mirrored.
- crap4rust measures every library crate but `fluxion-rx`, which defines no function until S6.
- cargo-shear runs with warnings denied. `fluxion-stream-time` lists its test-only optional dependencies in its
  `[package.metadata.cargo-shear] ignored`, with the reason; S6 takes them out.
- `fluxion-core`'s `std` now implies `alloc`: with its default features alone, `FluxionSubject` was missing.
- The Embassy tests of fluxion-stream-time name the one case `catch_unwind` can return there (`let Err(e) = result`),
  which `-D warnings` refused as an irrefutable `if let`.
- `Cargo.lock` is committed; the toolchain file names `llvm-tools` and both targets.
- The PowerShell scripts are in `docs/history/ci/`.

## S6, the three crates, in steps

| step | what |
|---|---|
| S6a | `fluxion-rx` becomes the library: fluxion-stream, fluxion-stream-time, fluxion-exec, fluxion-runtime and fluxion-ordered-merge move in as the modules `stream`, `time`, `exec`, `runtime` and `ordered_merge`, their features one set, their tests and benches with them; no behaviour changes, every test kept |
| S6b | `fluxion-core` without a runtime: `FluxionTask` moves to `fluxion-rx`; the `Fluxion` trait's thread bounds follow one feature `fluxion-rx`'s multi-threaded runtimes switch on |
| S6c | one ordered merge: the stream operators' indexed merge built on the generic one, the permutation tests holding both |
| S6d | the gates, the examples, the README and the docs follow: feature gating over `fluxion-rx`'s modules, `just runtimes` per crate, the baselines' entries moved with their files and nothing added |

A file moved keeps its baseline entries under its new path: the re-recorded baselines are checked rule by rule and file
by file against the old, through the move's own map from old path to new.

## S6a, as built

- `fluxion-rx` holds the five crates as modules: `stream`, `time`, `exec`, `runtime`, `ordered_merge`. Their sources,
  tests and benches moved with history; their READMEs went to `docs/crates/`. Paths inside the moved code gained the
  module (`crate::stream::...`), and the docs name `fluxion_rx::stream::...`. stream's and exec's logging macros were
  the same: one `logging` module at the root. Two modules keep the name of their parent (`runtime::runtime`,
  `ordered_merge::ordered_merge`), as the old crates' paths did, with clippy's `module_inception` allowed there.
- One test target, `tests/all_tests.rs`: the README's examples, `stream`, `exec` and `ordered_merge` gated on a
  multi-threaded runtime, as they always ran; `time` gating each runtime itself. Two stream test files that were test
  targets of their own (`into_fluxion_stream_tests`, `types_tests`, 47 tests) are modules of it now.
- Counted against the crates before the move: 788 tests under the default features as before (with 1 ignored, as
  before); 655 under smol and under async-std where 598 ran; Embassy alone the same 5.
- `fluxion-test-utils` no longer switches on `fluxion-core`'s tokio runtime: under Embassy it gave fluxion-core
  multi-threaded bounds the time operators' single-threaded ones refused (see the open points).
- The gates follow: feature gating, the WASM tests and the README sync over `fluxion-rx`; crap4rust over the three
  crates; twin4rust over `xtask`, the one package mirrored whole, its two missing test files written. The baselines,
  checked file by file and rule by rule through the move's map from old path to new: none grew (stern4rust 1330
  entries to 1321).
- Two doc links to `SubscribeLatestExt`, absent under Embassy, are plain text: the docs now build under every runtime.

## S6b, as built

- `fluxion-core` names no runtime and depends on none: tokio, smol, async-std and wasm-bindgen-futures left it, and
  its five `runtime-*` features gave way to one, `multi-threaded` (on by default, as tokio was), which asks
  `Send + Sync` of `Fluxion` and picks the thread-safe `FluxionSubject`; wasm32 ignores it, as it ignored tokio.
  fluxion-rx's tokio, smol and async-std runtimes switch it on.
- `FluxionTask` is `fluxion_rx::runtime::fluxion_task::FluxionTask`, compiled where its users are -- tokio, smol,
  async-std or wasm32 -- so it no longer builds, under Embassy or with no runtime, a spawn that drops its future.
  Its tests moved with it, `tests/runtime/<runtime>/`.
- The smol and async-std runs spawn on their own executors: `fluxion-core/runtime-tokio` is gone from them, and
  the open point below is closed. Four tests had relied on tokio running the spawned work on the test's own thread,
  between its awaits; on smol's and async-std's threads it runs at once. Measured over full runs, then fixed:
  - `subscribe_latest`'s single-item test slept on tokio's timer inside the spawned callback, and hung: it sleeps on
    async-io's, which every executor can drive.
  - Two `subscribe_latest` tests, the README's example among them, released the first item before the operator had
    pulled the rest, so the second could be processed too (async-std 3 in 100; smol 5 in 25 full runs): they wait
    until the operator has pulled the items.
  - `shared_with_transient_combine_latest_combines_subscribers` (6 in 300 full runs): `combine_latest` could poll
    the first subscriber just before the share served both, and the second just after. A third subscriber, served
    last, tells the test both hold the item.
  - `empty_source_stream_completes_subscribers_immediately` (4 in 150 async-std runs) closed the source before
    subscribing, and `subscribe()` could find the share closed -- its contract, which
    `subscribe_after_close_returns_error` tests. It subscribes first, then closes the empty source (owner,
    2026-12-16).

  No assertion changed. Each fixed test passes 300 of 300 alone on each runtime, and the suite 150 of 150 under
  smol and under async-std.
- Counted against the runs before: every test kept, the task tests (two per runtime) moved into fluxion-rx's runs (741 with the
  default features, 660 under smol and under async-std). fluxion-core's own smol, async-std and Embassy runs held
  nothing else and are gone, and so is its WASM run: its two WASM tests run in fluxion-rx's (7).
- The baselines through the move's map: nothing grew. One shuck4rust entry went with a gap, not a fix:
  `timeless-tests` sees tokio's sleep, not async-io's `Timer::after`, and the callback still sleeps 50 ms.

## S6c, as built

- One ordered merge: `ordered_merge::indexed_ordered_merge::IndexedOrderedMerge`, generic over its streams'
  type, so its thread bounds are the caller's. It buffers one item per stream and yields the smallest with the
  index of its stream, the lower index first on equal items, without waiting for a pending stream -- what both
  merges did. `ordered_merge::ordered_merge::OrderedMerge` wraps it, its API unchanged; the stream operators'
  `ordered_merge` and `ordered_merge_with_index` use it directly, and their own copy is gone.
- The stream operators' merge returned an error the moment it was polled; the core buffers it like any item, and
  `StreamItem` orders an error before every value, so it is yielded in the same poll, before anything buffered.
  The one difference is which streams are polled in that pass: the streams after the error's are polled too.
- Written first: four tests of the core, red until it existed; the permutation test, 216 send orders by six channel
  orders, runs through one driver over both merges -- the stream operators' run passed before the change and after.
- Every test kept, five added in each run that holds the merge's tests (746 by default, 665 under smol and under
  async-std); the baselines shrank by three entries and grew by none.

## S6d, as built

- The gates had followed in S6a and S6b: feature gating, the WASM tests, the README sync and `just runtimes` run over
  `fluxion-rx`, and the baselines' entries moved with their files. S6d is the docs.
- The crate guides are module guides, `docs/modules/{stream,time,exec,runtime,ordered_merge}.md`, moved with
  history. Their paths name `fluxion_rx::<module>::`, their TOML lines `fluxion-rx`; the README, the crate READMEs,
  CONTRIBUTING, INTEGRATION, the operator summary, the error-handling guide and the examples' READMEs name the
  three crates and the modules, and the README's build section `just stage1` and `just stage2`.
- The time and runtime guides were written against the code: one method per time operator, taking only a duration,
  on `DefaultRuntime`; no `_with_timer` methods, no `time::prelude`; `EmbassyTimer`, the `Runtime`, `Timer` and
  `MutexLike` traits as they are; the test commands are the stage-1 recipes.
- Checked, not read: every `use` of the three crates in those docs (61) compiles in a scratch crate over the
  workspace -- smol's under `runtime-smol`, Embassy's under `runtime-embassy` on nightly, and the one WASM path
  against its gates in the source, since the scratch crate cannot build for wasm32. Their relative links resolve, and
  `cargo xtask readme --check` passes.
- Paths that were gone: the test utilities' root re-exports (`fluxion_test_utils::Sequenced` is
  `fluxion_test_utils::sequenced::Sequenced`, the helpers `helpers::`), `FluxionStream` (`IntoFluxionStream`, or
  the prelude), `exec::ignore_errors` (a closure).
- `docs/CI_AUTOMATION_OPTIONS.md`, the choice the two stages settled, is in `docs/history/`. The history docs keep
  their text, so their links to the root no longer resolve: records, not guides.
- The CHANGELOG has an `[Unreleased]` section for 0.9.0, undated.

## S7, what the baselines hold, in steps

After S6 the baselines hold stern4rust 1,319 offences (690 entries), shuck4rust 322 (256), grout4rust 61 and one
dry4rust group. Each step takes one part of them, re-records the baselines and checks them entry by entry against
the old: the step's own entries go, nothing grows.

| step | what |
|---|---|
| S7a | imported paths: every fully qualified path in code becomes a `use` (905 offences, 670 of them `anyhow::Result` in test signatures) |
| S7b | the tests' shape: arrange-act-assert, timeless tests, test naming, tested public API (shuck4rust's 322) |
| S7c | the module registry: `lib.rs` and `mod.rs` list modules and nothing else (223); the facade, the prelude and the operators' cfg-selected re-exports go. The public paths change, so the owner decides their shape before it starts |
| S7d | the tests mirror the sources (paired-test-file 158, test-file-name-postfix, tests-layout), once S7c has settled where the sources live |
| S7e | the design rules (grout4rust's 61), the rest of stern4rust's (named-subject, ordered-impl-functions, the directory counts) and the dry4rust group |

## S7a, as built

- 900 of the 905 imported-path offences gone: every fully qualified path in the sources, tests and benches is a `use`.
  670 were `anyhow::Result` in test signatures, imported once per file. The README's examples, synced from their
  test files, import it too, and their dependency lines name `anyhow`.
- Where the short name was taken, an alias, the same in every file: the crate's own `Result` beside
  `core::result::Result as CoreResult`; the `Timer` trait beside each runtime's sleep future (`async_io::Timer as
  AsyncIoTimer`, `embassy_time::Timer as TimerFuture`, `smol::Timer as TimerFuture`); std's `Duration` beside
  `embassy_time::Duration as EmbassyDuration`.
- The runtimes' imports carry their runtime's `cfg`, as their items do. `FluxionTask::spawn` imports `spawn` from the
  one runtime its `cfg`s pick, and the tokio branch's `cfg`, equivalent, is now `feature = "runtime-tokio"`.
- `subscribe_latest` logged its one error through the crate's `error!` macro's two branches written out by hand:
  it calls `error!`, which does the same, `tracing` or not.
- The five left are `DefaultRuntime`'s selection in `time/mod.rs`: imports there are module-registry offences, so
  they go with S7c. The baselines, re-recorded and compared entry by entry: stern4rust 1,319 to 419, the 900
  imported paths and nothing else; grout4rust and shuck4rust unchanged.

## S7c, the module registry, in steps

The owner's choice (2026-12-16): strict, no prelude. Every import names the file that defines the item; no prelude,
and no re-export at either crate's root.

| step | what |
|---|---|
| S7c1 | the operators defined twice through `macro_rules!` (`Send + Sync` and not) become one definition each; their `mod.rs` re-export the one file until S7c3 |
| S7c2 | `fluxion-core`'s root re-exports go, and every user names the defining file |
| S7c3 | `fluxion-rx`'s facade goes: the root re-exports, the prelude, the per-operator re-exports; `DefaultRuntime` and the time aliases move into files of their own |

## S7c1, as built

- `fluxion_core::maybe_send::MaybeSend` and `maybe_sync::MaybeSync` are `Send` and `Sync` under `multi-threaded`
  outside wasm32 and empty otherwise, each with a blanket impl; `maybe_send_stream::MaybeSendStream` is a stream
  with both, for the `dyn` types. Inside the workspace `fluxion-rx`'s threaded runtimes switch `multi-threaded` on,
  so the two crates' `cfg`s agree.
- The 31 types written twice by a macro -- `Fluxion`, `FluxionSubject`, the 23 stream operators, the 5 time operators
  and the 2 exec operators -- are one file each, named for the type: `<operator>_ext.rs`, `fluxion_subject.rs`,
  `merged_stream.rs`, `into_fluxion_stream.rs`. Their `implementation.rs`, `multi_threaded.rs` and
  `single_threaded.rs` are gone.
- The tools cannot see into a `macro_rules!` body, so the unrolled code showed what had been there all along, and it
  was put right in the same step: the paths named in full are imported; each helper type is in a file of its own
  (`intermediate_state.rs`, `fluxion_shared.rs`, `partitioned_stream.rs`, and the time operators' streams); the free
  functions went into the impls that call them; impls list their functions in the rule's order.
- `ordered_merge_with_index` was `IndexedOrderedMerge::new` under another name, and is gone; its six callers build
  the merge directly.
- `ThrottleStream` armed a timer when built that nothing polled: it polls its timer only while throttling, and
  starts throttling with a new one. It starts without, as `DebounceStream` does; dry4rust had found its
  constructor identical to `TimeoutStream`'s.
- `TaskGuard` only cancelled a `FluxionTask` on drop, which a `FluxionTask` does itself: `PartitionedStream` holds the
  task.
- The helper types the operators construct across files are public with tests of their own, not `pub(crate)`
  (shuck4rust's public-or-private): the six time streams, `PartitionedStream::new` and `combine_latest`'s
  `IntermediateState`, 12 tests, each seen failing first. The time operators' modules are public to reach them.
- `tests/time` mirrors `src/time`, its five operator folders holding the new tests. The tests by runtime moved
  unchanged to `tests/runtime/<runtime>/time/`, beside each runtime's `FluxionTask` tests, under the same `cfg`s.
- Four findings were newly visible and are recorded for S7e, where design is decided: `partition`'s
  `(PartitionedStream, PartitionedStream)` (distinct-tuple-elements; the fix changes the public API) and grout4rust's
  three on `combine_latest`'s `IntermediateState`, which read its `Timestamped` generic as a dependency. Its twin in
  `with_latest_from`, with no bound, is not flagged.
- The baselines, re-recorded and compared entry by entry, moves mapped: stern4rust 419 to 290, grout4rust 61 to 62
  (the three above), shuck4rust 322 to 318.

## S7c2, as built

- `fluxion-core`'s `lib.rs` declares its modules and nothing else: the nine re-exports at its root are gone, and every
  user -- the three crates, their tests and benches, the examples, the README and the guides -- imports each item
  from its defining file. The rewrite parsed each `use` tree and named the module of every root item in it, in code,
  doc comments and the guides' Rust blocks alike, and the paths written out in prose and doc links with them.
- `fluxion_subject` was a folder holding one file, reached as `fluxion_subject::fluxion_subject`; it is one file,
  `fluxion_core::fluxion_subject::FluxionSubject`, its module docs at its head.
- Checks: every configuration of S7c1 builds and lints; the examples build; the README is in step with its test
  files; the guides' 59 `use` statements compile but for the 4 items built only under their own runtime, as in S6d.
- The baselines, compared entry by entry: stern4rust 290 to 281, the 11 module-registry entries and nothing else;
  grout4rust and shuck4rust unchanged, three entries re-keyed by the move.

## S7c3, as built

- `fluxion-rx`'s registries declare modules and nothing else: the root re-exports, both preludes, and every module's
  re-exports are gone, 85 items. `logging`, `runtime::impls::common` and `time::instant_timestamped` are public
  modules, no longer private ones. `DefaultRuntime` and the five `*Timestamped` aliases have a file each under
  `time/`, under the `cfg`s they had, the runtimes imported rather than named in full.
- Every user names the defining file, rewritten from a table of where each item is defined and which trait each
  operator method belongs to: a `use` through a re-export points at the definition, and a prelude glob became the
  traits its block calls. The compiler settled the rest -- a trait the table missed behind a nested turbofish, an
  import a prose mention had pulled in -- and imports the old and new paths had made duplicates were merged. Doc
  tests were compiled once with unused imports denied, and the imports the expansion had over-supplied removed.
- The 52 intra-doc links that resolved through a re-export name the definition. The operator summary described
  `*_with_timer` methods and a `time::prelude` that no longer exist; it describes the API as it is.
- Two doctests went with the preludes, with the owner's permission: `lib.rs`'s, which only imported the prelude,
  and `stream/prelude.rs`'s, marked `ignore`. fluxion-rx's doctests: 50 run and 1 ignored, now 49 run.
- Checks: every configuration of S7c1 builds and lints, the docs build with warnings denied under five feature sets,
  the examples build, the README is in step, and the guides' 50 `use` statements compile but for the 4 items built
  only under their own runtime.
- The baselines, compared entry by entry: stern4rust 281 to 189, the 87 module-registry entries and the 5 imported
  paths S7a left in `time/mod.rs`; grout4rust and shuck4rust unchanged.

## S7b, the tests' shape, in steps

| step | what |
|---|---|
| S7b1 | arrange-act-assert: every test reads Arrange, then Act/Assert pairs, each marker after a blank line (256) |
| S7b2 | timeless tests: no test sleeps or reads a clock (29) |
| S7b3 | the public API each test reaches, and the rest: tested-public-api (29), public-or-private (3), test-naming (1) |

## S7b1, as built

- 256 offences in 184 tests: 106 markers without a blank line before them, 73 tests without markers, and the rest
  with markers out of order -- an Act block carrying its own asserts, an Assert straight after Arrange, an Act with
  nothing after it.
- A test with only spacing to fix got its blank lines and nothing else. Every other one had its markers derived from
  its statements: setup is Arrange, its first send, drop, close, `await` or `next()` begins the Act, an assertion
  begins an Assert, and each later action begins the next Act. A marker goes above the comment its statement carries.
  The descriptions some markers carried went with them; the test's name and structure say it.
- By hand: the five smol multi-threaded tests acted inside the spawned task, and their Act now marks the spawn; the
  five Embassy harnesses that run a test and read how it panicked are Arrange & Act, then Assert; the compile-only
  bounds test is Arrange, then Act & Assert.
- Markers and blank lines only: no statement changed but one, `test_timestamped_trait_bounds_compile`, whose two
  bindings now sit together in its Arrange.
- The baselines: shuck4rust 318 to 62, the 256 arrange-act-assert entries; stern4rust and grout4rust unchanged.

## S7b2, as built

- 29 offences, every one a test that slept, raced a timer or bounded an await in time. 27 are gone; the two smol
  `delay` tests stay in the baseline (below).
- A sleep that only let a task reach its await point is now `yield_now()`, deterministic on the current-thread test
  runtime. A race against a 10-second sleep, there to say "the token wins", now races `pending()`. A `timeout(N, x)`
  around an await is now the await: "finishes within N ms" became "finishes", the outcome asserted as before, and a
  hang shows as a hung test instead of a failure at N ms (owner, 2026-12-16).
- fluxion-core's CancellationToken tests, with the bound each lost: `test_basic_cancellation_flow` (10 ms sleep, 10 s
  race), `test_cancel_from_multiple_threads` (10 ms sleep, 100 ms timeout),
  `test_cancellation_propagates_to_all_clones` (20 ms, 100 ms), `test_cancellation_with_select_macro` (10 ms, 10 s
  race, 100 ms), `test_cancelled_waits_until_cancel` (10 ms, 100 ms), `test_interleaved_wait_and_cancel` (5, 10 and
  5 ms sleeps, 200 ms), `test_late_waiters_see_cancellation` (50 ms), `test_multiple_waiters_all_notified` (100 ms),
  `test_nested_cancellation_hierarchies` (10 ms, two 100 ms), `test_race_condition_cancel_during_listen_registration`
  (100 ms), `test_stress_high_contention` (20 ms, 500 ms). `test_drop_token_before_cancel` asserted that a spawned
  waiter was still waiting after 100 ms; it now asserts that `cancelled()` is not ready once the token is dropped and
  that the clone is not cancelled.
- Sleeps that bounded nothing went: `test_sequenced_sequence_monotonic` slept 100 µs between items whose sequence comes
  from an atomic counter; `test_distinct_until_changed_fresh_timestamps` slept 10 ms twice between `Sequenced`
  items; `test_on_error_rapid_error_sequence` slept 200 ms after its errors, before a stream nobody had polled yet.
- `test_emit_when_alternating_false_conditions` slept 50 ms where its comment said "should NOT emit 3" and then
  accepted any value; the sleep is gone and the assertion names the value, 20, so it now checks that 3 was not
  emitted.
- Yields in place of sleeps: `test_into_fluxion_stream_late_sends` (two 10 ms sleeps in its sender),
  `test_partition_drop_both_streams_gracefully` (50 ms for the task to see its cancellation), and
  `test_subscribe_latest_single_item` (a 50 ms async-io sleep in its handler, which the tool does not see -- see the
  open points).
- The three `InstantTimestamped` tests slept 1 ms to get distinct instants; they now add 1 ms and 2 ms to the first.
- The Embassy tests run on embassy-time's `MockDriver` instead of the std driver: time moves only when a test calls
  `advance()`. Each test resets the clock, polls its stream once to start the operator's timer (asserting nothing is
  emitted yet -- new assertions), advances by what it used to sleep, then awaits. The helper `unwrap_stream` lost its
  timeout. The mock driver takes its lock through `critical-section`, a dev-dependency linked but never named, so
  `fluxion-rx` declares it to cargo-shear with that reason. The five tests went from 150 ms each to under 1 ms.
- Not changed: the two smol `delay` tests assert that 50 ms of delay took at least 40 ms of wall clock. async-io has
  no virtual clock, and without one the only timeless form drops the lower bound, which is the operator's contract.
  They stay in the baseline.
- Looped 300 times each with no failure: the CancellationToken tests, the tokio-run tests changed here, the Embassy
  tests.
- The baselines: shuck4rust 62 to 35, the 27 timeless-tests entries; stern4rust and grout4rust unchanged.

## S7b3, as built

- 33 entries: 29 public functions no test called, three half-public types, one test name. 31 are gone; `EmbassyInstant`'s
  two conversions wait for S7d, because their mirrored test, `tests/runtime/impls/embassy_tests.rs`, would give
  `tests/runtime` a sixth subfolder.
- Each type took the correction its consumers decide. `fluxion_subject`'s `SubjectState`, used by its own file alone,
  is a private record with `pub` fields. `subscribe_latest`'s `Context` is an object, and stern's `named-subject` wants
  it out of `subscribe_latest_ext.rs`; once out, another file names it, so it is `pub` and tested:
  `SubscribeLatestContext` in `exec/subscribe_latest/subscribe_latest_context.rs`. Its fields are private, so the
  operator sets the task through a new `set_task`; its record is private beside it as `ProcessingState`, a name
  grout4rust's `record-home` does not mistake for `MergedStream`'s type parameter `State`. `with_latest_from`'s
  `IntermediateState` moved to `stream/with_latest_from/intermediate_state.rs`, as `combine_latest`'s did in S7c1.
  Neither type was reachable in 0.8; both are in the CHANGELOG.
- New tests, red first where the code was new: `SubscribeLatestContext` (8) and `with_latest_from`'s
  `IntermediateState` (5) failed to resolve before the move. Over code that was already public, red was not seen:
  `CombinedState::pairs` (1), three helpers in fluxion-test-utils -- `recv_timeout`, `assert_no_recv` and `unwrap_all`,
  each on both outcomes (6) -- and its fixtures and builders, `tests/test_data_tests.rs` (6).
- `test_clone` is `test_clone_keeps_value_and_timestamp`, its body unchanged.
- The new `SubscribeLatestContext` and `IntermediateState` tests looped 300 times under tokio, smol and async-std with no
  failure.
- The baselines: shuck4rust 35 to 4 (tested-public-api 27, public-or-private 3, test-naming 1); grout4rust 62 to 57
  (records-and-objects 3, record-home 2); stern4rust 189 to 186 (named-subject 2, ordered-impl-functions 1).

## S7d, the test tree, in steps

stern4rust's `paired-test-file` (158) wants every `tests/a/b_tests.rs` beside a `src/a/b.rs`. The owner's answers
(2026-12-16):

- **Stream operators.** Each operator's four files -- plain, error, composition, composition-error -- merge into
  `<op>_ext_tests.rs`, one test file per source, every test kept with its name.
- **Runtimes.** The main time-operator tests go to `tests/time/<op>/<op>_ext_tests.rs`. What is runtime-specific -- an
  operator on smol's timer, `FluxionTask` on async-std -- tests that runtime's adapter and goes to
  `tests/runtime/impls/<runtime>_tests.rs`, gated per module as before. The five runtime folders go.
- **README examples.** The README's code blocks become doctests, each with a `#[tokio::main]` main; the five example
  test files and xtask's example sync go.
- **FluxionSubject's composition tests** move into the test file of the operator each composes the subject with.

Steps: S7d1 the registries and the strays with one obvious home; S7d2 the stream operators, the subject tests and the
permutation tests; S7d3 the runtime folders; S7d4 the README.

## S7d1, as built

- fluxion-core's `tests/all_tests.rs` declares `fluxion_error_tests`, `stream_item_tests` and `subject_error_tests`,
  which cargo built as test targets of their own; fluxion-core and fluxion-test-utils set `autotests = false` and name
  `all_tests` as their one target, so each test is built once. fluxion-test-utils gained the `all_tests.rs` it lacked.
- fluxion-core's `tests/tokio/` folder is gone: its two files sit beside the sources they test, gated as the folder was.
- `subscribe_tests.rs`, `subscribe_latest_tests.rs` and `into_fluxion_stream_tests.rs` moved to the mirrored paths of
  `subscribe_ext.rs`, `subscribe_latest_ext.rs` and `into_fluxion_stream.rs`, unchanged.
- Test counts unchanged: fluxion-core 118, fluxion-test-utils 70, fluxion-rx 772.
- The baselines: stern4rust 186 to 177 (paired-test-file 5, registry-completeness 3, tests-layout 1).

## S7d2, as built

- Each stream operator's four test files merged into one beside its source: `<op>_ext_tests.rs`, and for the three
  whose source has another name, `merged_stream_tests.rs` (`merge_with`), `ordered_stream_ext_tests.rs`
  (`ordered_merge`) and `take_while_ext_tests.rs` (`take_while_with`). `tests/stream/fluxion_shared/` became
  `tests/stream/share/fluxion_shared_tests.rs`, beside `src/stream/share/fluxion_shared.rs`. A script did the merge:
  every import expanded, unioned and regrouped by module, constants and helpers deduplicated where identical, each
  group sorted as the test-file structure asks, and the imports no test used dropped by the compiler's own report.
- One collision: on_error's plain and composition files each had a `test_on_error_chain_of_responsibility`, different
  tests. The composition one is `test_on_error_chain_of_responsibility_through_operators`.
- The 18 FluxionSubject composition tests moved to the file of the operator each composes the subject with -- the one
  its name leads with, or the first in its chain -- with the two helpers they read, `animal_legs` and `person_age`,
  copied to the two files whose tests read them.
- The permutation tests split: `test_ordered_merge_all_permutations` beside `ordered_merge.rs`,
  `test_ordered_stream_merge_all_permutations` beside `ordered_stream_ext.rs`, their shared helpers in
  `tests/ordered_merge/permutations.rs`, a helper module with no tests of its own.
- 772 tests before and after, the same names but the one renamed. The largest file is `on_error_ext_tests.rs`, 1,913
  lines.
- The baselines: stern4rust 177 to 86, the 91 paired-test-file entries outside `tests/runtime`.

## S7d3, as built

- The five runtime folders under `tests/runtime/` are gone. Each runtime's tests -- its `FluxionTask` tests, every
  time operator on its timer, single- and multi-threaded, and the helpers they shared -- are one file beside the
  adapter they exercise: `tests/runtime/impls/{tokio,smol,async_std,wasm,embassy}_tests.rs`, each module gated in
  `impls/mod.rs` as its folder was. tokio's single-threaded operator tests, the operators' own, merged into
  `tests/time/<op>/<op>_ext_tests.rs`, and its `InstantTimestamped` tests into `tests/time/instant_timestamped_tests.rs`.
- The gates are the folders' gates, to the test. Inside a runtime folder the `time` module carried a further gate --
  tokio's off beside smol or async-std, smol's off beside async-std, wasm's only under `runtime-wasm` alone -- and
  that gate now sits on each test, helper and import it covered. Per configuration, the same tests run as before, by
  name: 772 by default, 681 with every host runtime, 685 under smol and under async-std, 772 with Embassy beside the
  defaults, and Embassy alone 5 plus one new test.
- Merging named two things twice. smol's multi-threaded tests ran `futures::executor::block_on`, its single-threaded
  ones `smol::block_on`: the first is imported as `futures_block_on`. The Embassy tasks were each `test_impl` or
  `run_test`; they are `<op>_task`.
- New: `from_embassy_then_into_embassy_returns_the_instant`, the test S7b3 left for `EmbassyInstant`'s two
  conversions. Over code already public, so not seen red.
- shuck4rust sorts helpers without regard to case and does not know `#[wasm_bindgen_test]`, so `Person` follows the
  Embassy tasks and the WASM file is one alphabetical run of helpers and tests.
- The Embassy tests' README described compile-only, ignored tests that S7b2's mock driver replaced; it moved to
  `docs/history/embassy-timer-tests-README.md`.
- The docs' 24 links to test files and folders merged in S7d1 and S7d2, and one to the folder S7c2 flattened, point at the files
  now there; every relative link in the docs resolves.
- The baselines: stern4rust 86 to 24, the last 62 paired-test-file entries; shuck4rust 4 to 2, `EmbassyInstant`'s
  two, the smol delay tests' two moving with their file.

## S7d4, as built

- The README is `fluxion-rx`'s doc tests: `fluxion/src/readme.rs` includes it, declared under `cfg(doctest)` alone, so
  it is no module of the built crate. Its five Rust blocks, each a `#[tokio::test]` copied from a test file, are each a
  `main`; the five files -- `tests/example1_functional.rs`, `example2_composition.rs`, `example3_merge_with.rs`,
  `tests/exec/subscribe_example.rs`, `subscribe_latest_example.rs` -- are gone, and xtask's README sync with them:
  `cargo xtask readme`, its module and its 20 tests, and the `readme` recipe.
- Each `main` is `#[tokio::main(flavor = "current_thread")]`, the runtime `#[tokio::test]` gave them. On the
  multi-threaded default the `subscribe_latest` example failed 12 times in 1,500 runs under load: it waits until the
  source's fifth item is pulled, then expects it stored, which holds only while the subscriber shares `main`'s thread.
  On one thread, 0 in 1,500 under tokio, smol and async-std each, and the other four 0 in 300.
- The examples ran in four configurations: the four std runtimes together, smol alone, async-std alone and Embassy on
  nightly beside the defaults. The first runs them in `cargo test --doc`; `just runtimes` runs `--doc readme` beside
  the other three. Breaking one assertion fails its doc test.
- cargo-shear reads `src/readme.rs`, an attribute and no item, as an empty file: it is in `fluxion-rx`'s
  `ignored-paths`, the reason beside it.
- The sync also wrote the dependency versions in the README's `toml` blocks from the workspace's; they are kept by hand
  now, and S10 sets them.
- Counts: `fluxion-rx`'s doc tests 49 to 54, its tests 5 fewer in each configuration that ran the examples, xtask's
  tests 155 to 135. stern4rust 24 to 19, the five examples' `test-file-name-postfix` entries.

## S7e, the design, in steps

The owner's answers (2026-12-16): `partition` returns a record, `Partitioned { matching, non_matching }`;
`Sequenced`, `WithPrevious` and `InstantTimestamped` are objects, their fields private behind getters, and
`WithPrevious::as_pair` goes; fluxion-test-utils' helpers become extension traits, `TestStreamExt` on a stream and
`TestReceiverExt` on a receiver; `src/stream` stays flat, so its and `tests/stream`'s `directory-subfolder-count`
entries stay in the baseline -- 23 operators, one folder each, are the layout chosen -- and `benches/stream`'s
`directory-file-count` with them, one bench per operator.

Steps: S7e1 the runtime adapters; S7e2 the rest of stern4rust's -- the named subjects, the impl orders, `Item`,
`types.rs`, `CancellationToken`'s state; S7e3 `partition`; S7e4 the three objects; S7e5 the test helpers; S7e6 the
test data and the rest of grout4rust's; S7e7 the dry4rust group.

## S7e1, as built

- Each runtime's adapter is a folder, `src/runtime/impls/<runtime>/`, declared under its feature in `impls/mod.rs` --
  as its items each were before -- with one file per type: `<runtime>_runtime.rs`, `<runtime>_timer.rs`, and
  `<runtime>_sleep.rs` (smol, async-std) or `<runtime>_instant.rs` (WASM, Embassy). The per-line `cfg`s inside went.
- Spread over files, three private functions became public: `SmolSleep::new` and `AsyncStdSleep::new`, the timers'
  sleeps, each with two new tests seen red first (polled once, an hour is pending, zero is ready), and
  `WasmInstant::now`, the WASM timer's clock.
- Embassy's two duration conversions are `EmbassyInstant`'s private functions; the timer sleeps until
  `(self.now() + duration).into_embassy()`, which is what embassy-time's `Timer::after` computes.
- The tests follow: `tests/runtime/impls/<runtime>/<runtime>_runtime_tests.rs`, `EmbassyInstant`'s round trip in
  `embassy_instant_tests.rs`. Every path to an adapter -- sources, tests, benches, the two examples, the guides -- names
  the new file.
- The baselines: stern4rust 19 to 14, the five named subjects; grout4rust 57 to 46, nine single-implemented types and
  the two free conversions; shuck4rust's two smol delay entries moved with their file.

## S7e2, as built

- Named after their subjects: `stream/types.rs` split into `with_previous.rs` and `combined_state.rs`, its tests
  likewise; `runtime/mutex.rs` is `mutex_like.rs`; fluxion-test-utils' `error_injection.rs` is
  `error_injecting_stream.rs`, its test file with it; `take_while_ext.rs`'s `Item` moved to `take_while_item.rs` as
  `TakeWhileItem`, `take_while_ext.rs` keeping the trait.
- `CancellationToken`: its state, `Inner`, is `TokenState`, a private record -- grout4rust's record-home matched the
  bare name `Inner` against every `T::Inner`. `Cancelled` has a file of its own; it reached the token's private state,
  so it is built by `Cancelled::new(&token)` and listens through `CancellationToken::listen()`, both new and public,
  their four tests seen red first.
- The impls of `StreamItem`, `FluxionError`, `CombinedState` and `WithPrevious` list constructors, then `pub`
  functions, each alphabetical.
- Counts: fluxion-core's tests 118 to 122; fluxion-rx's 767, the types tests split 19 and 18. stern4rust 14 to 5 --
  `partition`'s and `as_pair`'s tuples wait for S7e3 and S7e4, the three directory counts stay; grout4rust 46 to 42.

## S7e3, as built

- `partition` returns `Partitioned { matching, non_matching }`, a record in `stream/partition/partitioned.rs`, for
  stern4rust's distinct-tuple-elements; its two streams are the tuple's, in its order. Every caller destructures it:
  the 40 tests, the bench's three, the guides' and the module doc's examples.
- stern4rust 5 to 4.

## S7e4, as built

- `WithPrevious`, `InstantTimestamped` and `Sequenced` are objects, their fields private, for grout4rust's
  records-and-objects: `previous()` is an `Option<&T>`, `current()` and `value()` a `&T`, and an
  `InstantTimestamped`'s instant comes from `HasTimestamp::timestamp()`. Five tests, red first: each getter's.
- About a thousand reads followed, driven by the compiler: a read of a borrowed item calls the getter and
  dereferences it where it is compared; an owned item, whose field the old code moved out, calls `into_inner()`; a
  test building a new value from a borrowed one clones it. The time tests compile under one runtime only, so they
  were converted under tokio alone, then all twelve configurations.
- `test_sequenced_clone_independence` pushed onto the clone's field, which no longer exists: it pushes onto the
  clone's moved-out value instead, with the same three assertions.
- `WithPrevious::as_pair` stays until the owner decides on its two tests; stern4rust's distinct-tuple-elements entry
  stays with it.
- The doc tests, the README, the guides and the embassy-sensors and wasm-dashboard examples read the getters.
- grout4rust 42 to 39.

## S7e5, as built

- `fluxion-test-utils`' six stream and receiver helpers are two extension traits, for grout4rust's
  returned-mutations and constructor-injection: `TestStreamExt` (`unwrap_next`, `unwrap_all`,
  `assert_no_element_emitted`, `assert_ended`) on any `Stream + Unpin`, and `TestReceiverExt` (`recv_timeout`,
  `assert_no_recv`) on an `UnboundedReceiver`. Their 13 tests moved into `test_stream_ext_tests.rs` and
  `test_receiver_ext_tests.rs`, failing first for want of the traits; the `unwrap_stream` and `assert_stream_ended`
  tests follow the methods' names.
- 2,044 calls rewritten in 48 files, with the README's, the guides' and the doc tests'. A turbofish on the old
  helper (`unwrap_stream::<Sequenced<i32>, _>`) had told the compiler a stream's item type; a method takes its type
  from the stream, so the annotation moved to the operator that makes the stream, `scan_ordered::<Sequenced<i32>, _,
  _>` or `unwrap_value::<…>`, in 33 places.
- The four runtime test files with a local `unwrap_stream` keep it; the archived design notes are untouched.
- grout4rust 39 to 29.

## S7e6, as built

- `TestData`'s seventeen fixtures, free functions beside it, are its associated functions, for grout4rust's
  owned-functions: the fourteen named ones first, then `animal`, `person` and `plant`, as stern4rust orders
  constructors. `test_data_tests.rs` called them first and failed for want of them. 2,573 calls in 42 files follow.
- `DataVariant` has its file, `data_variant.rs` (record-home). `Person`, `Animal` and `Plant` lose `new` and are
  records (records-and-objects): 99 constructions became literals.
- The benches' own types have files: `OrderedF64` and `Record` beside the stream benches, `BenchValue` beside the
  subject bench. `fluxion-core` sets `autobenches = false`, as it sets `autotests`: `subject_bench.rs` had been
  built a second time as a bench target of its own, holding no benchmark.
- `fluxion-test-utils`' README lists the fixtures there are, with their values, in place of fixtures that never
  existed (`person_carol`, `plant_tulip`) and fields the records never had (`id`).
- grout4rust 29 to 3. The three left are `combine_latest`'s `IntermediateState`, which grout4rust reads as taking
  its `Timestamped` bound as an injected dependency; `with_latest_from`'s `IntermediateState`, built alike without
  the bound, is not flagged. They stay in the baseline, to be reported to grout4rust.

## S7e7, as built

- dry4rust's one baseline entry, `SmolSleep`'s and `AsyncStdSleep`'s `poll`, had matched nothing since S5. Written
  with full paths when S3 recorded it, the function was above the 25-node floor; with its paths imported it is one
  short line below it, and the gate has reported `0 groups suppressed` since. Re-recorded at the same floor and
  scope, the baseline holds no group. The two sleeps are still alike; under the floor, they stay two types.

## S7e8, as built

- `WithPrevious::as_pair` is gone, with the owner's leave, and its two tests with it:
  `test_with_previous_as_pair_none` and `test_with_previous_as_pair_some`. `previous()` and `current()`, each tested
  since S7e4, return the two values; the two tests that destructured the pair read them so, their assertions as
  they were. The stream guide's `combine_with_previous` example reads them too, in place of the fields S7e4 made
  private. stern4rust 4 to 3.

## S7e9, as built

- `fluxion_mutex.rs` was two `pub use` lines, parking_lot's `Mutex` with `std` and spin's without: a re-export shim,
  which stern4rust's `module-registry` does not see outside `lib.rs` and `mod.rs`. With the owner's choice it is a
  type, `FluxionMutex<T>`, holding the one or the other, with `new` and `lock`; `lock` returns
  `impl DerefMut<Target = T>`, the two guards being different types. Its three tests were written first and failed
  for want of it. The eleven operators, `FluxionSubject` and three test files hold it; two of those test files had
  imported `MutexLike` only because `Arc<parking_lot::Mutex<T>>` implements it, and no longer do.
- `FUTURE_ARCHITECTURE.md`'s plan, now ADR-0017, stands: the operators on their runtime's `Runtime::Mutex`, and
  `FluxionMutex` gone, in 0.11. `CLAUDE.md`'s no-shims rule says what the gate does not catch.

## S8, the dependencies, in rounds

`cargo ripe4rust plan` on 2026-12-16 (S7e6's tree): Rust 1.91.1 to 1.100.1, criterion 0.7 to 0.8 and spin 0.10 to
0.12 asked; embassy-executor 0.10 and gloo-timers 0.4 ripening. The toolchain was asked only because no gates were
declared.

| step | what |
|---|---|
| S8a | the gates and the published crates declared to ripe4rust |
| S8b | Rust 1.100.1 (ripe once the gates are declared) |
| S8c | criterion 0.8 (asked: 163 lines in 33 files name it) |
| S8d | spin 0.12 (asked: young, in two crates' public API) |

embassy-executor 0.10 waits until it is no longer young. gloo-timers 0.4 waits for async-std, kept for 0.9.0, which
requires 0.3: moving it would build both.

## S8a and S8b, as built

- `[workspace.metadata.ripe4rust]` declares `just stage1` and `just stage2` as the gates and the three crates as
  published, so a breaking dependency in their public API is a breaking change of theirs.
- Rust 1.100.1. Its clippy asks for `checked_div` in `scan_ordered`'s average-age test, the one finding; the
  closure's result is unchanged.
- Cargo 1.100 warns of dependencies a build does not use: `spin` in `fluxion-core` (used without `std` only),
  `embassy-time`, `gloo-timers` and `js-sys` in `fluxion-rx` (used on their runtime or target only), and the
  `smol` and `async-std` dev-dependencies in the builds that leave their runtime out. They are warnings, not
  failures; moving `gloo-timers` and `js-sys` under a `wasm32` target table would silence two of them, left for a
  later release.

## S8c, as built

- criterion 0.8.2, a dev-dependency of the benches alone. Its one breaking change, async-std support dropped, does
  not reach them: they import `Criterion`, `BenchmarkId` and `Throughput`, use `std::hint::black_box` and drive no
  async executor through criterion. The lock adds `alloca` (MIT) and `page_size` (MIT or Apache-2.0), which
  criterion uses to randomise the memory layout between measurements, and `winapi` for `page_size` on Windows.

## S8d, as built

- spin 0.12.3, in the workspace and in the four examples' locks. Its type shows through `fluxion-core`'s
  `fluxion_mutex::Mutex` without `std` and through the Embassy runtime's `Mutex`, so the move is a breaking change
  of ours, taken in the breaking release. ripe4rust said wait, 0.12.x being young; the line is four releases and
  seven months old, and between 0.10 and 0.12.3 spin renamed `Lazy` to `LazyLock`, raised its MSRV to 1.71, fixed
  unsoundness in `FairMutex`, `Once` and the `lock_api` `RwLock`, none of which fluxion uses, and left `Mutex`,
  `MutexGuard` and the `mutex` and `spin_mutex` features as they were.

## S8e, as built

- parking_lot 0.13.0, a unit the plan showed only after S8d: 0.12.x stale while 0.13.x is active, and in two
  crates' public API, so ripe4rust asked and recommended migrating now. Its `Mutex` is `fluxion_mutex::Mutex` with
  `std` and every threaded runtime's `Mutex`: a breaking change of ours, taken in the breaking release like spin's.
  0.13 reworked the raw `lock_api` layer, dropped eventual fairness and the `hardware-lock-elision` feature and
  raised its MSRV to 1.95; fluxion calls `Mutex::new` and `lock` and holds `MutexGuard`, all unchanged. The
  workspace builds one parking_lot; the two examples on tokio's full feature set build 0.12.5 for tokio beside it.

## S9, the history, in steps

Measured on 2026-12-16: of the clone's 4.1 GB, all but about 8.5 MB is benchmark reports -- `main`'s
`benches/baseline`, written by 351 bot commits, and the same files on `gh-pages`, published by 351 more. The owner's
choice: strip the reports and keep the code history, and delete the nine old branches on GitHub (`master` and eight
`feature/*`).

| step | what |
|---|---|
| S9a | `bench.yml` publishes with `force_orphan`: `gh-pages` holds the latest report alone and no longer grows |
| S9b | a bundle of every ref as it stands, kept until the owner lets it go |
| S9c | `git filter-repo` drops `benches/baseline` from every commit; the bot's commits, left empty, fall away; the tags follow their commits |
| S9d | every rewritten commit signed again, rebuilt with `git commit-tree -S` from its own tree, parents, author, committer and message |
| S9e | `gh-pages` as one signed commit holding its latest tree |
| S9f | with the owner's yes for each: `main`, the tags and `gh-pages` force-pushed, the nine branches deleted |

## S9a, as built

- `bench.yml`'s publish step sets `force_orphan` in place of `keep_files`: each run replaces `gh-pages` with one commit
  holding that run's report, which is all the regression check reads, so the branch stops gaining a full report a
  run.

## S9b to S9f, as built (2026-12-16)

- S9b: `~/scratch/fluxion-pre-s9.bundle`, every ref as it stood, verified complete; kept until the owner lets it go.
- S9c: in a mirror, `git filter-repo --path benches/baseline/ --invert-paths --prune-degenerate never`, with a
  mailmap the owner asked for: every author, committer and tagger is the `umbertogotti.dev` address. The bot's 351
  commits fell away -- 416 by the push, the bot having added 65 meanwhile, all of them `benches/baseline` alone -- and
  every merge stayed: the default would have dropped 40 merges left degenerate, 17 of them feature merges with their
  messages. Each of the 816 commits kept has its original's tree less `benches/baseline`, and its names, dates and
  message, checked one by one; no old address is left in a message or a file.
- S9d: every commit rebuilt with `git commit-tree -S` from its own tree, parents, author, committer and message, and
  every tag with `git tag -s` from its tagger, date and message: all signed again, each checked against its filtered
  original.
- S9e: `gh-pages` is one signed commit holding the report published on 2026-12-16, in place of 416.
- S9f, with the owner's yes: the Benchmarks workflow disabled (the old `bench.yml` still on `main` ran daily and on
  each push to `main`), `main`, the eleven tags and `gh-pages` force-pushed with a lease, `master` and the eight
  `feature/*` branches deleted. The clone went from 4.5 GB to 18 MB; GitHub reports its own size again once it has
  collected the old objects.
- The local branches and tags moved onto the rewritten history; this branch's tree is unchanged.
- For S10: the merge brings `main` the on-demand `bench.yml`, after which the Benchmarks workflow can be enabled again.

## S11, as built (2026-12-16)

- The owner asked for every example to run in stage 2, from one xtask action as the old `build.ps1` did, and for the
  benchmarks to move to stage 3 or later.
- `cargo xtask examples` runs `xtask::examples::example_catalogue::ExampleCatalogue`'s four examples, each an
  `ExampleGate` of build and run steps, each step an `Invocation` the `CommandRunner` runs from the example's directory,
  killed past its time limit:
  - stream-aggregation and legacy-integration: `cargo build --release`, then `cargo run --release` within 120 s.
  - embassy-sensors: built for `thumbv7em-none-eabihf`, then run on QEMU's mps2-an386 within 60 s. The firmware
    exits through semihosting after its 30-second demo, so a run past the limit fails; the recipe it replaces
    accepted `timeout`'s 124. `qemu-system-arm` missing fails the gate instead of skipping the run.
  - wasm-dashboard: built for `wasm32-unknown-unknown`. Nothing built it before; it is a browser page, so nothing
    here runs it.
- `just stage2` is `cargo xtask stage2`: the examples first, then the house tools. Stage 1 no longer runs them.
  `just examples` runs them alone; `just stage3` is the benchmarks, on demand as `just bench` was.
- CI's stage-2 job installs `qemu-system-arm`.
- A time limit counts in ticks of an injected `Ticker`: `SystemTicker` sleeps one period per tick, and the test's
  `NoWaitTicker` does not, so the time-limit test waits for nothing (grout4rust's `injected-time`, shuck4rust's
  `timeless-tests`).
- xtask's tests 135 to 152: the gate's five, the catalogue's five, the runner's three (the time limit on unix only,
  stopping a `sleep 30`), the two failures' three, the ticker's one.

## B, the bugs D2 found, in slices (owner, 2026-12-17: "fix all the bugs first")

D2's rustdoc pass recorded them in `PLAN-DOCS.md`. Each slice writes its tests first and sees them fail, brings the
rustdoc, the guides and the ADRs to the new behaviour, adds a CHANGELOG `### Fixed` entry, and passes stage 1 and
stage 2.

| slice | fixes |
|---|---|
| B1 | fluxion-core: `Cancelled`'s `unwrap`; `HasTimestamp::Timestamp` bound by `MaybeSend + MaybeSync`, proved by a fluxion-core run without `multi-threaded`; `#![forbid(unsafe_code)]` in the three crates |
| B2 | an ordering agrees with equality: `InstantTimestamped` and fluxion-test-utils' `Sequenced` compare the timestamp, then the value; `CombinedState` and `WithPrevious` compare the timestamp first |
| B3 | `IndexedOrderedMerge` stops polling a stream that has ended |
| B4 | `merge_with` runs its function as a value leaves the merge, on one function shared by every value |
| B5 | `take_while_with` ends when its predicate fails |
| B6 | `partition` and `share` look at their cancellation before their source; `share` reads its source from its first subscription |
| B7 | `subscribe_latest` goes idle when cancelled with an item queued, and listens before it checks |
| B8 | `sample` re-arms its timer after an empty period and stays ended; `sample` and `timeout` start their timers at the first poll |
| B9 | `TokioTimer::now` reads tokio's clock, paused or not |
| B10 | `runtime-wasm` compiles off `wasm32`; `WasmTimestamped` exists wherever `WasmRuntime` does |
| B11 | `with_latest_from`'s unused bound; the two test names that say more than their tests check |

Not bugs, left as they are: under tokio, `partition` and `share` spawn when called, so they need a runtime, as
`tokio::spawn` does; the five WASM runtime tests wait on the browser's timer, which has no virtual clock, like the two
smol `delay` tests.

## Open points

- **The smol and async-std spawn paths were never tested** -- closed in S6b: their runs spawn on their own executors.
- **shuck4rust's `timeless-tests` misses async-io's `Timer::after`.** It flags a test sleeping on tokio's timer, not
  one sleeping on async-io's. `subscribe_latest`'s single-item test, unreported since S6b, yields instead since S7b2.
  Still unreported: the three async-std tests (`debounce`, two `sample`) that wait on async-io's real timer for the
  operator to fire, timeless only with a virtual clock async-io lacks, like the two smol `delay` tests.
- **Two examples were outside the format gate** -- closed after S6d: `just format` checks embassy-sensors and
  legacy-integration beside the WASM dashboard.

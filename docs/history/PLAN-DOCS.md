# Plan: fluxion's documentation, for 0.9.0

The owner asked on 2026-12-16 for a full assessment of the documentation, a fresh and more concise structure, and the
ADRs it needs. This file holds the assessment, the structure, the ADR catalogue and the slices. Like
`PLAN-0.9.0.md`, it moves to `docs/history` at the release.

## The assessment, 2026-12-16

28 markdown files outside `docs/history`, 14,150 lines, plus the rustdoc (`stream/mod.rs` alone has 679 `//!` lines,
`exec/mod.rs` 323). Every claim was checked against the code.

- **The operator reference exists four times**: `docs/modules/stream.md` and `exec.md`, `FLUXION_OPERATOR_SUMMARY.md`,
  and the rustdoc, with the README's lists beside them. Only the README is compiled, and most of the other code blocks
  no longer compile:
  - futures `mpsc` receivers handed to `into_fluxion_stream`, which takes `async_channel` (11 times in `stream.md`
    alone);
  - `tx.send(..).unwrap()` on a futures sender (20 times);
  - `Sequenced::with_sequence`, which does not exist (14 times);
  - `None` as `subscribe`'s required error callback (11 times in `exec.md`).
- **Statements that contradict the code:**
  - **Ordering.** The draft ADR 001, `CLAUDE.md`, `stream/mod.rs` and `ordered_merge.md` describe a merge that
    holds items back until no earlier one can arrive (a watermark). The merge holds one item per stream and yields the
    smallest ready one without waiting -- and so did 0.8.0's.
  - **Errors.** `ERROR-HANDLING.md` and the summary define `LockError`, `UserError` and `MultipleErrors`. `FluxionError`
    has two variants, and `FluxionMutex` cannot fail.
  - **`subscribe` and `subscribe_latest`.** The docs say `subscribe` stops at the first error; it never does. They say
    `subscribe_latest` cancels the handler in flight; it never does, and its own rustdoc says both.
  - **`emit_when`.** The docs say it buffers; it keeps the latest value only.
  - **Runtimes.** The docs say Embassy needs a hand-written timer (`EmbassyTimer` ships) and that WASM is automatic
    (it needs `runtime-wasm`).
  - **Operator counts.** The docs count 27 operators, 24 of them on Embassy. There are 29, 26 of them on Embassy.
- **Stale identity:**
  - `fluxion/README.md` describes a container crate that re-exports others.
  - `FUTURE_ARCHITECTURE.md` describes 0.8.0 as current.
  - `ROADMAP.md` (1,012 lines) has no 0.9.0, and its history repeats the CHANGELOG release by release.
  - `FLUXION_OPERATORS_ROADMAP.md` dates itself "v0.8.9".
- **Design studies never closed**, and the only ADR is a draft that is false against the code:
  - `SUBJECT_DESIGN_CONSIDERATIONS.md` is partly implemented, differently.
  - `docs/archive/UNORDERED_API_STRATEGY.md` (2,157 lines) was rejected in 0.4.0.
  - `FUTURE_ARCHITECTURE.md` targeted its phase 1 at 0.9.0, and it was not done.
- **Example READMEs:**
  - stream-aggregation names streams and a pipeline it does not have.
  - legacy-integration names types that do not exist.
  - The wasm-dashboard's run instructions name tools its script does not use; the script is Windows only.
  - embassy-sensors is mostly right.
- **Top level:**
  - `CONTRIBUTING.md` describes the old CI and unit tests in `mod tests`.
  - The README is 775 lines. It repeats the guides, links into `docs/history`, carries a personal Author section,
    and shows a codecov badge with nothing uploading.
  - The CHANGELOG compares against a tag that does not exist.
  - `CODE_OF_CONDUCT.md` is dated before the project.

## The structure

One home per fact: **the reference is the rustdoc**, **the why is an ADR**, **the how-to is a guide**, and **the README
is the front page**. Every Rust block compiles: the guides join the README as doc tests, so stage 1 catches a guide
that drifts. Retired text goes verbatim to `docs/history`.

| file | holds | lines, from → to |
|---|---|---|
| `README.md` | crates.io page of `fluxion-rx`: what it is, install, runtime selection, a quick start, its doc-tested examples, an operator index, links | 775 → ~300 |
| `CHANGELOG.md` | release notes; links and typo fixed; `[0.9.0]` at the release | kept |
| `CONTRIBUTING.md` | setup, tools, the three stages, the rules in short (CLAUDE.md holds them in full) | 265 → ~120 |
| `SECURITY.md` | how to report a vulnerability, signed commits | new, ~20 |
| `CODE_OF_CONDUCT.md`, `NOTICE.md`, `LICENSE` | as they are; the date fixed | kept |
| `ROADMAP.md` | forward only, with the operators roadmap folded in | 1,274 → ~60 |
| `CLAUDE.md` | the agent instructions, corrected, pointing to ADRs rather than plans, with where each kind of doc goes | 143 → ~150 |
| `fluxion-core/README.md`, `fluxion-test-utils/README.md` | crates.io pages, one compiled example each | 425 → ~110 |
| `docs/README.md` | the map of the docs | new, ~30 |
| `docs/guides/timestamps-and-ordering.md` | the three timestamp patterns, what ordering guarantees, the timestamp each operator emits | from INTEGRATION.md and the summary, ~150 |
| `docs/guides/errors.md` | errors as items, `on_error`, where an error ends a stream | from ERROR-HANDLING.md, ~120 |
| `docs/guides/runtimes.md` | choosing a runtime, Embassy and WASM set-up, a custom timer | from runtime.md and time.md, ~150 |
| `docs/ADRs/` | the catalogue below, `NNNN-title.md`, with an index | 190 → ~1,000 |
| `examples/*/README.md` | what it shows, how to run it, what it prints | 877 → ~250 |
| rustdoc | each operator: behaviour, errors, the timestamp it emits, runtimes, one doc-tested example | corrected and completed |

Retired to `docs/history`: `docs/modules/*.md`, `FLUXION_OPERATOR_SUMMARY.md`, `FLUXION_OPERATORS_ROADMAP.md`,
`ERROR-HANDLING.md`, `INTEGRATION.md`, `FUTURE_ARCHITECTURE.md`, `docs/design/`, `docs/archive/`, ADR 001's draft,
`fluxion/README.md`, and ROADMAP's past releases. About 14,150 lines become about 4,300, 1,564 of them the CHANGELOG.

## The ADR catalogue

`docs/ADRs/NNNN-title.md`: Status, Context, Decision, Consequences, Alternatives, Evidence. A superseded ADR stays and
names its successor.

| ADR | decision | status | absorbs |
|---|---|---|---|
| 0001 | Ordering: a one-slot ordered merge, the smallest ready item first, ties to the lower index, errors before values | Accepted | ADR 001 draft, `ordered_merge.md` |
| 0002 | Timestamps belong to the items, set where they enter; `Sequenced` for tests, `InstantTimestamped` for the time operators | Accepted | INTEGRATION.md's model, the summary's timestamp table |
| 0003 | Errors are stream items (`StreamItem`), never a short-circuit; where an error ends a stream | Accepted | ERROR-HANDLING.md's philosophy |
| 0004 | One library, runtimes chosen by feature: `DefaultRuntime` by precedence, `FluxionTask`, the operators absent under Embassy | Accepted | runtime.md, time.md |
| 0005 | Thread-safety bounds through `MaybeSend` and `MaybeSync`, one definition per operator | Accepted | PLAN-0.9.0 S7c1 |
| 0006 | `no_std` with `alloc` | Accepted | the CHANGELOG's 0.6 entries |
| 0007 | Operator state behind `FluxionMutex` | Accepted | PLAN-0.9.0 S7e9 |
| 0008 | Subjects and shared streams: hot, multicast, `T: Clone`, no timestamps assigned | Accepted | SUBJECT_DESIGN_CONSIDERATIONS.md |
| 0009 | Ordered operators only; arrival order through `futures::stream::select` | Accepted | UNORDERED_API_STRATEGY.md |
| 0010 | Three crates | Accepted | PLAN-0.9.0 S6 |
| 0011 | Every import names its defining file: no prelude, no re-exports | Accepted | PLAN-0.9.0 S7c |
| 0012 | Tests: integration only, mirrored, timeless, under every runtime | Accepted | PLAN-0.9.0 S7b, S7d |
| 0013 | Gates: three stages, baselines that only shrink | Accepted | PLAN-0.9.0, CI_AUTOMATION_OPTIONS.md |
| 0014 | Benchmarks on demand, nothing committed back | Accepted | PLAN-0.9.0 S9 |
| 0015 | Dependencies in ripe4rust rounds; async-std kept under its advisory | Accepted | PLAN-0.9.0 S8, `deny.toml` |
| 0016 | Documentation: the rustdoc is the reference, every Rust block compiles | Accepted | this plan |
| 0017 | Locking, spawning and channels in `Runtime` | Proposed | FUTURE_ARCHITECTURE.md |

## The owner's decisions, 2026-12-16

- ADR-0001 records what the code does: ordering holds among items ready together, not globally. Every doc that
  describes a waiting merge is corrected.
- The rustdoc is the only operator reference. The markdown copies move to history, and the README keeps a short
  operator index.
- The guides compile as doc tests, as the README does.
- FUTURE_ARCHITECTURE becomes ADR-0017, Proposed, targeted at 0.11, and moves to history.

## Slices

Each slice has its own commit, with stage 1 and stage 2 green. No doc test is dropped: a block that leaves the README
moves into the rustdoc as a doc test.

| slice | what |
|---|---|
| D1 | the ADRs and their index; ADR 001's draft, FUTURE_ARCHITECTURE, `docs/design` and `docs/archive` to history |
| D2 | the rustdoc as the reference: each operator documented and corrected (ordering, `subscribe`, `subscribe_latest`, `emit_when`, crate names), `OrderedMerge`, `combine_latest` and `time` given docs; `docs/modules` and the summary to history |
| D3 | the three guides, compiled as doc tests; INTEGRATION.md and ERROR-HANDLING.md to history |
| D4 | the READMEs: the root condensed, the two crates', the four examples'; `fluxion/README.md` to history |
| D5 | the top level: CONTRIBUTING, SECURITY, ROADMAP, CODE_OF_CONDUCT, the CHANGELOG's links, CLAUDE.md, `docs/README.md` |
| D6 | at the release: this plan and PLAN-0.9.0 to history; the README's and guides' versions |

## As built (2026-12-16)

The slices landed as three commits, each on a tree with stage 1 and stage 2 green: D1; D2 with D3, because the
13 doc tests that left `stream/mod.rs` went into the guides in the same commit; D4 with D5, all markdown.

- The rustdoc of every operator was rewritten by three agents, one per group, each on its own worktree, and
  reviewed here; every changed source line is a doc comment. Their findings are below.
- The guides are four, not three: `composing-operators.md` holds `stream/mod.rs`'s eight chaining examples, which
  were compiled and never run. Each now runs.
- fluxion-rx's doc tests: 54 to 70. Stage 1's other counts and nextest's 1,025 are unchanged.
- The README keeps all five examples, so it is ~520 lines, not ~300: the runtimes recipe runs exactly those under
  smol, async-std and Embassy.
- The README's and the guides' versions stay `0.8.0` until the release moves the manifests (D6).
- `examples/wasm-dashboard/src/app.rs` and `config.rs` were in no module tree and named modules and a `config.toml`
  that do not exist; `examples/wasm-dashboard/.vscode/settings.json` was still tracked; `embassy-sensors`' `main.rs`
  module doc claimed all five time operators and `combine_latest`. All three settled in D4: the dead files removed,
  the settings to `docs/history/vscode/`, the module doc rewritten to `src/fusion.rs`.

## Found in the code on the way

These are not doc problems. They are recorded here so a slice or the owner can take them up:

- `fluxion-core/src/cancelled.rs:42` unwraps, despite the no-unwrap rule. Fixed in B1.
- `HasTimestamp::Timestamp` requires `Send + Sync` unconditionally, unlike the `MaybeSend` bounds elsewhere. Fixed in
  B1.
- Neither `lib.rs` has `#![forbid(unsafe_code)]`. Fixed in B1, in fluxion-test-utils too.
- Three WASM runtime tests sleep. Five do, on the browser's timer, which has no virtual clock: left (`PLAN-0.9.0.md`, B).

D2's rustdoc pass on the operators found, each checked by a throwaway test and documented as it behaves:

- `IndexedOrderedMerge` polls a stream again after it has ended: a `futures::stream::unfold` input panics. The docs
  tell callers to `.fuse()` such streams. Fixed in B3.
- `merge_with` runs its state function when a value enters the merge, not when it leaves: two values ready together
  update the state in poll order, not timestamp order. Fixed in B4.
- `merge_with` clones its state function for every value, so a closure's own mutable captures reset each time. Fixed in B4.
- `take_while_with` does not end when its predicate fails: it drops the values, still passes errors, and ends only
  when both inputs end. Fixed in B5.
- `CombinedState`'s derived `Ord` compares the values first and the timestamp last, so a later merge orders the
  states by value. Fixed in B2.
- `with_latest_from`'s bound `R::Timestamp: From<T::Timestamp>` is never used. Fixed in B11.
- `WithPrevious`'s derived `Ord` compares `previous` before `current`, so it too orders by value, not by timestamp:
  in an ordered merge `WithPrevious(None, ts 10)` comes before `WithPrevious(Some(ts 1), ts 2)`. Fixed in B2.
- `partition`'s task polls the source before its cancellation (`select` is biased to the first future): once both
  streams are dropped, a source that is always ready is never released. `share` avoids it: dropping it closes the
  subject. Fixed in B6.
- `share` on a multi-thread runtime may lose items between `share()` and the first `subscribe()`: its task starts
  reading at once. Fixed in B6.
- Under Tokio, `partition` and `share` panic outside a runtime, as `tokio::spawn` does; now documented.
- `subscribe_latest` never returns if its token is cancelled while an item waits: the task breaks without clearing
  `is_processing` (reproduced with a paused clock). Its `wait_for_processing_complete` checks the flag before it
  listens, so a notify in between could be missed on a multi-thread runtime (read, not reproduced). Fixed in B7.
- `sample` does not poll its new timer after an empty period, so the next value leaves when it arrives, not at the
  tick; and it polls an ended source again while it holds a value. Fixed in B8.
- `sample` and `timeout` build their timer in `new`, so under Tokio they panic outside a runtime. Fixed in B8.
- `InstantTimestamped`'s `Ord` compares the timestamp only while `PartialEq` compares the value too, against std's
  rule that `cmp == Equal` agrees with `==`; a test asserts it. Fixed in B2.
- `TokioTimer::now()` reads `std::time::Instant`, so stamps ignore tokio's paused clock while the timers follow it.
  Fixed in B9.
- `--no-default-features --features runtime-wasm` does not compile off `wasm32`; `WasmTimestamped` is absent when
  `runtime-tokio` is on too, though `DefaultRuntime` is then WASM's. Fixed in B10.
- Two test names say more than their tests check: `subject_in_middle_gate_error_terminates_stream` (checks the error
  is passed on) and `test_with_latest_from_secondary_emits_first_no_output` (sends on the primary only). Fixed in B11.

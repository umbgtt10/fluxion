# Migrating from 0.8 to 0.9

0.9 merges fluxion's eight crates into three, makes every import name the file that defines its item, and fixes
behaviours that 0.8 got wrong. Cargo does not move you: for a 0.x crate, 0.8 to 0.9 is a breaking step, so
`cargo update` keeps you on 0.8 until you change your `Cargo.toml`. 0.8.0 stays on crates.io.

Most of the move is the compiler's to report: a crate that is gone, an import that no longer resolves, a field that
is private now. What it cannot report is in [Changes that still compile](#changes-that-still-compile): read that
section before you ship. Every change is in the [CHANGELOG](../../CHANGELOG.md).

0.9 needs Rust 1.95 or later, which parking_lot 0.13 asks for.

## Dependencies

Three crates remain: `fluxion-rx`, `fluxion-core` and `fluxion-test-utils`. The others ended at their last version;
each is a module of `fluxion-rx` or `fluxion-core` now:

| until 0.8 | from 0.9 |
|---|---|
| `fluxion-stream` | `fluxion_rx::stream` |
| `fluxion-stream-time` | `fluxion_rx::time` |
| `fluxion-exec` | `fluxion_rx::exec` |
| `fluxion-runtime` | `fluxion_rx::runtime` |
| `fluxion-ordered-merge` | `fluxion_rx::ordered_merge` |
| `fluxion-merge` (ended at 0.2.1) | `fluxion_rx::stream::merge_with` |
| `fluxion-error` (ended at 0.1.1) | `fluxion_core::fluxion_error` |

Each of the seven has a last release, 0.9.0, with no code: its page names the module above, and building it fails
with the same message. Their earlier versions stay on crates.io and keep working.

```toml
[dependencies]
fluxion-rx = "0.9"
fluxion-core = "0.9"

[dev-dependencies]
fluxion-test-utils = "0.9"
```

The runtime features moved with the crates:

- `fluxion-rx` has all five: `runtime-tokio` (the default), `runtime-smol`, `runtime-async-std`, `runtime-wasm` and
  `runtime-embassy`. In 0.8 the last two were features of `fluxion-stream-time` and `fluxion-runtime` only.
- `fluxion-core` names no runtime. Its `runtime-*` features are gone; `multi-threaded`, on by default, asks for
  `Send` and `Sync`. A `no_std` build turns the default features off and keeps `alloc`.

## Imports

Nothing is re-exported any more: no `fluxion_rx::prelude`, no `fluxion_stream::prelude`, and no item at a crate's
root. Each item is imported from the file that defines it, the module path naming that file. An operator's trait is
`<module>::<operator>::<file>::<Trait>`:

| until 0.8 | from 0.9 |
|---|---|
| `fluxion_rx::prelude::*` | each trait from its file, as below |
| `fluxion_core::{StreamItem, Timestamped, HasTimestamp}` | `fluxion_core::stream_item::StreamItem`, `fluxion_core::timestamped::Timestamped`, `fluxion_core::has_timestamp::HasTimestamp` |
| `fluxion_core::{FluxionError, Result, ResultExt}` | `fluxion_core::fluxion_error::{FluxionError, Result, ResultExt}` |
| `fluxion_core::{FluxionSubject, SubjectError}` | `fluxion_core::fluxion_subject::FluxionSubject`, `fluxion_core::subject_error::SubjectError` |
| `fluxion_core::CancellationToken` | `fluxion_core::cancellation_token::CancellationToken` |
| `fluxion_core::Fluxion`, `fluxion_core::IntoStream` | `fluxion_core::fluxion::Fluxion`, `fluxion_core::into_stream::IntoStream` |
| `fluxion_core::FluxionTask` | `fluxion_rx::runtime::fluxion_task::FluxionTask` |
| `fluxion_core::fluxion_mutex::Mutex` | `fluxion_core::fluxion_mutex::FluxionMutex` |
| `fluxion_stream::CombineLatestExt` | `fluxion_rx::stream::combine_latest::combine_latest_ext::CombineLatestExt` |
| `fluxion_stream::{CombinedState, WithPrevious}` | `fluxion_rx::stream::combined_state::CombinedState`, `fluxion_rx::stream::with_previous::WithPrevious` |
| `fluxion_stream::OrderedStreamExt` | `fluxion_rx::stream::ordered_merge::ordered_stream_ext::OrderedStreamExt` |
| `fluxion_stream::{FluxionShared, ShareExt}` | `fluxion_rx::stream::share::fluxion_shared::FluxionShared`, `fluxion_rx::stream::share::share_ext::ShareExt` |
| `fluxion_stream::TakeWhileExt` | `fluxion_rx::stream::take_while_with::take_while_ext::TakeWhileExt` |
| `fluxion_stream::MergedStream`, `fluxion_merge::MergedStream` | `fluxion_rx::stream::merge_with::merged_stream::MergedStream` |
| `fluxion_stream::IntoFluxionStream` | `fluxion_rx::stream::into_fluxion_stream::into_fluxion_stream::IntoFluxionStream` |
| `fluxion_stream_time::DebounceExt` | `fluxion_rx::time::debounce::debounce_ext::DebounceExt` |
| `fluxion_stream_time::{TokioTimestamped, InstantTimestamped}` | `fluxion_rx::time::tokio_timestamped::TokioTimestamped`, `fluxion_rx::time::instant_timestamped::InstantTimestamped` |
| `fluxion_stream_time::DefaultRuntime` | `fluxion_rx::time::default_runtime::DefaultRuntime` |
| `fluxion_stream_time::TokioRuntime` | `fluxion_rx::runtime::impls::tokio::tokio_runtime::TokioRuntime` |
| `fluxion_exec::SubscribeExt` | `fluxion_rx::exec::subscribe::subscribe_ext::SubscribeExt` |
| `fluxion_ordered_merge::{OrderedMerge, OrderedMergeExt}` | `fluxion_rx::ordered_merge::ordered_merge::{OrderedMerge, OrderedMergeExt}` |

The other operators follow the pattern: `map_ordered::map_ordered_ext::MapOrderedExt`,
`throttle::throttle_ext::ThrottleExt`, `subscribe_latest::subscribe_latest_ext::SubscribeLatestExt`, and so on, under
`stream`, `time` or `exec`. The other runtimes' types follow `TokioRuntime`'s: `fluxion_rx::time::smol_timestamped::SmolTimestamped`,
`fluxion_rx::runtime::impls::smol::smol_runtime::SmolRuntime`.

## API changes

| until 0.8 | from 0.9 |
|---|---|
| `let (matching, non_matching) = s.partition(p);` | `let Partitioned { matching, non_matching } = s.partition(p);`, `Partitioned` from `stream::partition::partitioned` |
| `pair.previous`, `pair.current` (`WithPrevious`) | `pair.previous()` (an `Option<&T>`), `pair.current()` |
| `pair.as_pair()` | `pair.previous()` and `pair.current()` |
| `item.value`, `item.timestamp` (`InstantTimestamped`) | `item.value()`, `HasTimestamp::timestamp(&item)` |
| `ordered_merge_with_index(streams)` | `IndexedOrderedMerge::new(streams)`, from `ordered_merge::indexed_ordered_merge` |
| `fluxion_stream::take_while_with::Item` | `fluxion_rx::stream::take_while_with::take_while_item::TakeWhileItem` |
| `fluxion_runtime::mutex` | `fluxion_rx::runtime::mutex_like` |
| `fluxion_rx::fluxion_exec` | `fluxion_rx::exec` |

`merge_with`'s function no longer needs `Clone`, and `with_latest_from`'s result no longer needs a timestamp that
converts from the source's: code that met those bounds still compiles.

In `fluxion-test-utils`:

| until 0.8 | from 0.9 |
|---|---|
| `unwrap_stream(&mut s, ms)` | `s.unwrap_next(ms)`, with `test_stream_ext::TestStreamExt` |
| `unwrap_all(&mut s, ms)`, `assert_no_element_emitted(&mut s, ms)` | `s.unwrap_all(ms)`, `s.assert_no_element_emitted(ms)` |
| `assert_stream_ended(&mut s, ms)` | `s.assert_ended(ms)` |
| `recv_timeout(&mut rx, ms)`, `assert_no_recv(&mut rx, ms)` | `rx.recv_timeout(ms)`, `rx.assert_no_recv(ms)`, with `test_receiver_ext::TestReceiverExt` |
| `test_data::person_alice()` and the other fixtures | `TestData::person_alice()`, from `test_data::TestData` |
| `Person::new(name, age)`, and `Animal`'s and `Plant`'s | `Person { name, age }`, or `TestData::person(name, age)` |
| `sequenced.value` | `sequenced.value()` |
| `error_injection::ErrorInjectingStream` | `error_injecting_stream::ErrorInjectingStream` |

A 0.8 test:

```text
use fluxion_rx::prelude::*;
use fluxion_test_utils::{test_channel, unwrap_stream, Sequenced};

let (tx, source) = test_channel::<Sequenced<i32>>();
let (matching, _) = source.partition(|n: &i32| n % 2 == 0);
let mut evens = matching.combine_with_previous();

tx.unbounded_send(Sequenced::with_timestamp(2, 1))?;
tx.unbounded_send(Sequenced::with_timestamp(4, 2))?;

let first = unwrap_stream(&mut evens, 500).await.unwrap();
assert!(first.previous.is_none());
let second = unwrap_stream(&mut evens, 500).await.unwrap();
assert_eq!(second.previous.unwrap().value, 2);
assert_eq!(second.current.value, 4);
```

The same test in 0.9:

```rust
use fluxion_rx::stream::combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt;
use fluxion_rx::stream::partition::partition_ext::PartitionExt;
use fluxion_rx::stream::partition::partitioned::Partitioned;
use fluxion_test_utils::helpers::test_channel;
use fluxion_test_utils::sequenced::Sequenced;
use fluxion_test_utils::test_stream_ext::TestStreamExt;

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> anyhow::Result<()> {
let (tx, source) = test_channel::<Sequenced<i32>>();
let Partitioned { matching, non_matching: _ } = source.partition(|n: &i32| n % 2 == 0);
let mut evens = matching.combine_with_previous();

tx.unbounded_send(Sequenced::with_timestamp(2, 1))?;
tx.unbounded_send(Sequenced::with_timestamp(4, 2))?;

let first = evens.unwrap_next(500).await.unwrap();
assert!(first.previous().is_none());
let second = evens.unwrap_next(500).await.unwrap();
assert_eq!(second.previous().map(|item| *item.value()), Some(2));
assert_eq!(*second.current().value(), 4);
# Ok(())
# }
```

## Changes that still compile

These are fixes: 0.8 did not do what its documentation said. Code that compiles against 0.9 may still have relied
on the old behaviour. Each line says what to look for.

- **Ordering of the combined types.** `CombinedState` and `WithPrevious` order by timestamp first, and
  `InstantTimestamped` (so `TokioTimestamped` and its siblings) and `Sequenced` by timestamp, then value. A merge
  after `combine_latest` or `combine_with_previous` emitted them in the order of their values. Look for a merge,
  sort or `BTreeMap` over these types.
- **`merge_with`** runs an input's function as its value leaves the merge, in the order the results are emitted;
  it ran as the value entered. It keeps one function per input, so what the function captures lasts from one value
  to the next; it cloned the function for every value. Look for a function with captured state.
- **`take_while_with`** ends when its predicate fails. It dropped the later values but passed errors on, and ended
  only when both inputs had ended. Look for code that waited for errors after the predicate failed.
- **`share`** reads its source from the first subscription, not from the call, so items ready before the first
  `subscribe` are no longer lost. **`partition` and `share`** check their cancellation before reading their source,
  so once dropped they stop before reading another item.
- **`subscribe_latest`** returns when its token is cancelled while an item waits; its future never resolved.
- **`sample`** emits a value that arrives after an empty period at the end of its period; it emitted it at once.
  It stays ended once its source has ended.
- **`sample` and `timeout`** start their timer at the first poll, not in the call, so the first period or timeout
  counts from there.
- **`TokioTimer::now`** reads tokio's clock, so under a paused clock (`tokio::time::pause`, `start_paused`) a stamp
  moves only when the clock is advanced, and items stamped at the same instant tie; the tie goes to the stream
  merged first ([ADR-0001](../ADRs/0001-ordering-by-a-one-slot-merge.md)). Look for tests with a paused clock that send
  several items without advancing it.
- **Every merging operator** fuses its inputs: an input that has ended is not polled again.

# Runtimes

fluxion runs on tokio, smol, async-std, WASM and Embassy. A cargo feature picks the runtime, and no code names it: the
operators that need a timer, a clock or a task take them from the runtime the features select. The decisions are
[ADR-0004](../ADRs/0004-runtimes-chosen-by-feature.md), [ADR-0005](../ADRs/0005-thread-safety-through-maybesend.md)
and [ADR-0006](../ADRs/0006-no-std-with-alloc.md).

## Choosing one

| feature | runtime | needs | `Send + Sync` items |
|---|---|---|---|
| `runtime-tokio` (default) | tokio | `std` | yes |
| `runtime-smol` | smol | `std` | yes |
| `runtime-async-std` | async-std | `std` | yes |
| `runtime-wasm` | the browser, through `gloo-timers` | `std`, `wasm32` | no |
| `runtime-embassy` | Embassy, through `embassy-time` | `alloc` | no |

Off `wasm32`, `runtime-wasm` still builds but brings no runtime: on its own it gives no time operators.

Turn off the default features to pick another one:

```toml
[dependencies]
fluxion-rx = { version = "0.8.0", default-features = false, features = ["runtime-smol"] }
```

With more than one turned on, the time operators use the first of tokio (not on `wasm32`), smol, async-std, Embassy
and WASM (on `wasm32` only). That choice is `fluxion_rx::time::default_runtime::DefaultRuntime`.

## What each runtime offers

Every runtime has the stream operators, `subscribe`, and the five time operators: `debounce`, `throttle`, `sample`,
`delay` and `timeout`. Four things spawn a task, and fluxion has no spawner on Embassy, so Embassy has none of them:
`partition`, `share`, `subscribe_latest` and `FluxionTask`.

Under tokio, smol and async-std every item and closure must be `Send + Sync`; under WASM and Embassy nothing need
be. fluxion writes the bound once, as `MaybeSend` and `MaybeSync`.

## Items for the time operators

A time operator's items carry the runtime's own instant: `InstantTimestamped<T, R>`, named per runtime as
`TokioTimestamped`, `SmolTimestamped`, `AsyncStdTimestamped`, `WasmTimestamped` and `EmbassyTimestamped`. The
operators time their windows on the runtime's timer from each item's arrival; none reads the timestamp. With tokio's
clock paused, a test runs a window without waiting for it:

```rust
use fluxion_core::stream_item::StreamItem;
use fluxion_core::timestamped::Timestamped;
use fluxion_rx::runtime::impls::tokio::tokio_timer::TokioTimer;
use fluxion_rx::runtime::timer::Timer;
use fluxion_rx::stream::into_fluxion_stream::into_fluxion_stream::IntoFluxionStream;
use fluxion_rx::time::throttle::throttle_ext::ThrottleExt;
use fluxion_rx::time::tokio_timestamped::TokioTimestamped;
use futures::{poll, StreamExt};
use std::time::Duration;
use tokio::time::sleep;

# #[tokio::main(flavor = "current_thread", start_paused = true)]
# async fn main() -> anyhow::Result<()> {
let (tx, rx) = async_channel::unbounded();
let mut throttled = rx.into_fluxion_stream().throttle(Duration::from_millis(100));

tx.try_send(TokioTimestamped::new(1, TokioTimer.now()))?;
let first = throttled.next().await;
assert_eq!(first.and_then(StreamItem::ok).map(Timestamped::into_inner), Some(1));

tx.try_send(TokioTimestamped::new(2, TokioTimer.now()))?;
assert!(poll!(throttled.next()).is_pending());

sleep(Duration::from_millis(150)).await;
tx.try_send(TokioTimestamped::new(3, TokioTimer.now()))?;
let next = throttled.next().await;
assert_eq!(next.and_then(StreamItem::ok).map(Timestamped::into_inner), Some(3));
# Ok(())
# }
```

## Without `std`

On Embassy, fluxion needs `alloc` and nothing more. `fluxion-core` builds with `default-features = false` and the
`alloc` feature; `fluxion-rx` with `default-features = false` and `runtime-embassy`. The
[embassy-sensors example](../../examples/embassy-sensors) runs that build under QEMU, in `just stage2`.

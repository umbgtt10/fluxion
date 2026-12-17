# Fluxion

[![CI](https://github.com/umbgtt10/fluxion/actions/workflows/ci.yml/badge.svg)](https://github.com/umbgtt10/fluxion/actions/workflows/ci.yml)
[![Documentation](https://docs.rs/fluxion-rx/badge.svg)](https://docs.rs/fluxion-rx)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)
[![Crates.io](https://img.shields.io/crates/v/fluxion-rx.svg)](https://crates.io/crates/fluxion-rx)
[![Downloads](https://img.shields.io/crates/d/fluxion-rx.svg)](https://crates.io/crates/fluxion-rx)

Fluxion is a reactive streams library for Rust whose items carry their own timestamps. Operators that combine
streams order their inputs by those timestamps, and an error travels down a pipeline as an item instead of ending
it. It runs on tokio, smol, async-std, WASM and Embassy (`no_std` + `alloc`), picked by a cargo feature, and has no
`unsafe` code.

**Upgrading from 0.8?** 0.9 merges the eight crates into three and moves every import; some fixes change behaviour
without a compile error. [Migrating from 0.8 to 0.9](docs/guides/migrating-to-0.9.md) lists each change.

## Getting started

```toml
[dependencies]
fluxion-rx = "0.9.0"
fluxion-core = "0.9.0"
async-channel = "2.5"
futures = "0.3"
tokio = { version = "1.49", features = ["macros", "rt-multi-thread"] }

[dev-dependencies]
fluxion-test-utils = "0.9.0"
anyhow = "1.0"
```

tokio is the default runtime. Another one is a feature away, with the default features off -- see
[the runtimes guide](docs/guides/runtimes.md):

```toml
fluxion-rx = { version = "0.9.0", default-features = false, features = ["runtime-smol"] }
```

Every import names the file that defines the item, as the examples below show. Each example is a doc test of
`fluxion-rx`, so it compiles and runs in every CI build; they use `fluxion-test-utils`' `Sequenced<T>`, an item
stamped by a counter.

### Sampling one stream when another fires

`take_latest_when` emits the source's latest value each time the trigger stream emits a value that passes its
predicate, stamped with the trigger's timestamp:

```rust
use anyhow::Result;
use async_channel::unbounded;
use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_rx::stream::into_fluxion_stream::into_fluxion_stream::IntoFluxionStream;
use fluxion_rx::stream::take_latest_when::take_latest_when_ext::TakeLatestWhenExt;
use fluxion_test_utils::sequenced::Sequenced;
use fluxion_test_utils::test_stream_ext::TestStreamExt;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Value {
    Int(i32),
    Bool(bool),
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    // Arrange
    let (tx_int, rx_int) = unbounded::<Sequenced<Value>>();
    let (tx_trigger, rx_trigger) = unbounded::<Sequenced<Value>>();

    let int_stream = rx_int.into_fluxion_stream();
    let trigger_stream = rx_trigger.into_fluxion_stream();

    let mut pipeline = int_stream.take_latest_when(trigger_stream, |_| true);

    // Act
    tx_int.try_send(Sequenced::with_timestamp(Value::Int(10), 1))?;
    tx_int.try_send(Sequenced::with_timestamp(Value::Int(20), 2))?;
    tx_int.try_send(Sequenced::with_timestamp(Value::Int(30), 3))?;
    tx_trigger.try_send(Sequenced::with_timestamp(Value::Bool(true), 4))?;

    // Assert
    let result1 = pipeline.unwrap_next(500).await.unwrap();
    assert!(matches!(result1.value(), Value::Int(30)));
    assert_eq!(result1.timestamp(), 4);

    // Act
    tx_int.try_send(Sequenced::with_timestamp(Value::Int(40), 5))?;
    tx_trigger.try_send(Sequenced::with_timestamp(Value::Bool(true), 6))?;

    // Assert
    let result2 = pipeline.unwrap_next(500).await.unwrap();
    assert!(matches!(result2.value(), Value::Int(40)));
    assert_eq!(result2.timestamp(), 6);

    // Act
    tx_int.try_send(Sequenced::with_timestamp(Value::Int(50), 7))?;
    tx_trigger.try_send(Sequenced::with_timestamp(Value::Bool(true), 8))?;

    // Assert
    let result3 = pipeline.unwrap_next(500).await.unwrap();
    assert!(matches!(result3.value(), Value::Int(50)));
    assert_eq!(result3.timestamp(), 8);

    Ok(())
}
```

### Combining streams, then filtering

`combine_latest` emits the latest value of every stream, once each has one; `filter_ordered` keeps the states that
pass:

```rust
use anyhow::Result;
use async_channel::unbounded;
use fluxion_core::timestamped::Timestamped;
use fluxion_rx::stream::combine_latest::combine_latest_ext::CombineLatestExt;
use fluxion_rx::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt;
use fluxion_rx::stream::into_fluxion_stream::into_fluxion_stream::IntoFluxionStream;
use fluxion_test_utils::sequenced::Sequenced;
use fluxion_test_utils::test_stream_ext::TestStreamExt;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Value {
    Int(i32),
    Str(String),
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    // Arrange
    let (tx_int, rx_int) = unbounded::<Sequenced<Value>>();
    let (tx_str, rx_str) = unbounded::<Sequenced<Value>>();

    let int_stream = rx_int.into_fluxion_stream();
    let str_stream = rx_str.into_fluxion_stream();

    let mut pipeline = int_stream
        .combine_latest(vec![str_stream], |_| true)
        .filter_ordered(|combined| matches!(combined.values()[0], Value::Int(x) if x > 50));

    // Act
    tx_str.try_send(Sequenced::with_timestamp(Value::Str("initial".into()), 1))?;
    tx_int.try_send(Sequenced::with_timestamp(Value::Int(30), 2))?;
    tx_int.try_send(Sequenced::with_timestamp(Value::Int(60), 3))?;
    tx_str.try_send(Sequenced::with_timestamp(Value::Str("updated".into()), 4))?;
    tx_int.try_send(Sequenced::with_timestamp(Value::Int(75), 5))?;

    // Assert
    let result1 = pipeline.unwrap_next(500).await.unwrap();
    let state1 = result1.into_inner();
    let combined1 = state1.values();
    assert!(matches!(combined1[0], Value::Int(60)));
    assert!(matches!(combined1[1], Value::Str(ref s) if s == "initial"));

    let result2 = pipeline.unwrap_next(500).await.unwrap();
    let state2 = result2.into_inner();
    let combined2 = state2.values();
    assert!(matches!(combined2[0], Value::Int(60)));
    assert!(matches!(combined2[1], Value::Str(ref s) if s == "updated"));

    let result3 = pipeline.unwrap_next(500).await.unwrap();
    let state3 = result3.into_inner();
    let combined3 = state3.values();
    assert!(matches!(combined3[0], Value::Int(75)));
    assert!(matches!(combined3[1], Value::Str(ref s) if s == "updated"));

    Ok(())
}
```

### Folding several streams into one state

`merge_with` merges streams into a single state that every value updates, in the order the values are emitted, as a
repository or an event-sourced aggregate does:

```rust
use anyhow::Result;
use fluxion_rx::stream::merge_with::merged_stream::MergedStream;
use fluxion_test_utils::helpers::test_channel;
use fluxion_test_utils::sequenced::Sequenced;
use fluxion_test_utils::test_stream_ext::TestStreamExt;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Event {
    UserCreated { id: u32, name: String },
    OrderPlaced { user_id: u32, amount: u32 },
    PaymentReceived { user_id: u32, amount: u32 },
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Default)]
struct Repository {
    total_users: u32,
    total_orders: u32,
    total_revenue: u32,
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    // Arrange
    let (tx_users, user_stream) = test_channel::<Sequenced<Event>>();
    let (tx_orders, order_stream) = test_channel::<Sequenced<Event>>();
    let (tx_payments, payment_stream) = test_channel::<Sequenced<Event>>();

    let user_created1 = Sequenced::with_timestamp(
        Event::UserCreated {
            id: 1,
            name: "Alice".into(),
        },
        1,
    );
    let user_created2 = Sequenced::with_timestamp(
        Event::UserCreated {
            id: 2,
            name: "Bob".into(),
        },
        2,
    );
    let order_placed1 = Sequenced::with_timestamp(
        Event::OrderPlaced {
            user_id: 1,
            amount: 100,
        },
        3,
    );
    let payment_received1 = Sequenced::with_timestamp(
        Event::PaymentReceived {
            user_id: 1,
            amount: 100,
        },
        4,
    );
    let order_placed2 = Sequenced::with_timestamp(
        Event::OrderPlaced {
            user_id: 2,
            amount: 200,
        },
        5,
    );

    let mut repository_stream = MergedStream::seed::<Sequenced<Repository>>(Repository::default())
        .merge_with(user_stream, |event: Event, repo: &mut Repository| {
            if let Event::UserCreated { .. } = event {
                repo.total_users += 1;
            }
            repo.clone()
        })
        .merge_with(order_stream, |event: Event, repo: &mut Repository| {
            if let Event::OrderPlaced { .. } = event {
                repo.total_orders += 1;
            }
            repo.clone()
        })
        .merge_with(payment_stream, |event: Event, repo: &mut Repository| {
            if let Event::PaymentReceived { amount, .. } = event {
                repo.total_revenue += amount;
            }
            repo.clone()
        });

    // Act
    tx_users.unbounded_send(user_created1)?;
    tx_users.unbounded_send(user_created2)?;
    tx_orders.unbounded_send(order_placed1)?;
    tx_payments.unbounded_send(payment_received1)?;
    tx_orders.unbounded_send(order_placed2)?;

    // Assert
    let state1 = repository_stream.unwrap_next(500).await.unwrap();
    assert_eq!(state1.value().total_users, 1);
    assert_eq!(state1.value().total_orders, 0);
    assert_eq!(state1.value().total_revenue, 0);

    let state2 = repository_stream.unwrap_next(500).await.unwrap();
    assert_eq!(state2.value().total_users, 2);

    let state3 = repository_stream.unwrap_next(500).await.unwrap();
    assert_eq!(state3.value().total_orders, 1);

    let state4 = repository_stream.unwrap_next(500).await.unwrap();
    assert_eq!(state4.value().total_revenue, 100);

    let state5 = repository_stream.unwrap_next(500).await.unwrap();
    assert_eq!(state5.value().total_orders, 2);

    Ok(())
}
```

### Consuming a stream

`subscribe` hands every item to an async handler, one at a time; an error the handler returns goes to the error
callback, and the subscription goes on:

```rust
use anyhow::Result;
use fluxion_core::cancellation_token::CancellationToken;
use fluxion_rx::exec::subscribe::subscribe_ext::SubscribeExt;
use futures::channel::mpsc::unbounded;
use futures::lock::Mutex as FutureMutex;
use std::sync::Arc;
use tokio::spawn;
use tokio_stream::StreamExt as _;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Item {
    id: u32,
    value: String,
}

#[derive(Debug, thiserror::Error)]
#[error("Test error: {0}")]
struct TestError(String);

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    // Arrange
    let (tx, rx) = unbounded::<Item>();
    let stream = rx;

    let results = Arc::new(FutureMutex::new(Vec::new()));
    let (notify_tx, mut notify_rx) = unbounded();

    let process_func = {
        let results = results.clone();
        let notify_tx = notify_tx.clone();
        move |item: Item, _ctx: CancellationToken| {
            let results = results.clone();
            let notify_tx = notify_tx.clone();
            async move {
                results.lock().await.push(item);
                let _ = notify_tx.unbounded_send(());
                Ok::<(), TestError>(())
            }
        }
    };

    let task = spawn(async move {
        stream
            .subscribe(process_func, |_| {}, None)
            .await
            .expect("subscribe should succeed");
    });

    let item1 = Item {
        id: 1,
        value: "Alice".to_string(),
    };
    let item2 = Item {
        id: 2,
        value: "Bob".to_string(),
    };
    let item3 = Item {
        id: 3,
        value: "Charlie".to_string(),
    };

    // Act
    tx.unbounded_send(item1.clone())?;
    notify_rx.next().await.unwrap();

    // Assert
    assert_eq!(*results.lock().await, vec![item1.clone()]);

    // Act
    tx.unbounded_send(item2.clone())?;
    notify_rx.next().await.unwrap();

    // Assert
    assert_eq!(*results.lock().await, vec![item1.clone(), item2.clone()]);

    // Act
    tx.unbounded_send(item3.clone())?;
    notify_rx.next().await.unwrap();

    // Assert
    assert_eq!(*results.lock().await, vec![item1, item2, item3]);

    drop(tx);
    task.await.unwrap();

    Ok(())
}

```

`subscribe_latest` handles only the newest item: items that arrive while the handler runs are dropped, except the
last, which it handles next:

```rust
use anyhow::Result;
use fluxion_core::cancellation_token::CancellationToken;
use fluxion_rx::exec::subscribe_latest::subscribe_latest_ext::SubscribeLatestExt;
use futures::channel::mpsc::unbounded;
use futures::lock::Mutex as FutureMutex;
use std::sync::Arc;
use tokio::spawn;
use tokio_stream::StreamExt as _;

#[derive(Debug, thiserror::Error)]
#[error("Error")]
struct Err;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    // Arrange
    let (tx, rx) = unbounded::<u32>();
    let (pulled_tx, mut pulled_rx) = unbounded::<()>();
    let rx = rx.map(move |id| {
        pulled_tx.unbounded_send(()).ok();
        id
    });
    let completed = Arc::new(FutureMutex::new(Vec::new()));
    let (notify_tx, mut notify_rx) = unbounded();
    let (gate_tx, gate_rx) = unbounded::<()>();
    let gate_rx_shared = Arc::new(FutureMutex::new(Some(gate_rx)));
    let (start_tx, mut start_rx) = unbounded::<()>();
    let start_tx_shared = Arc::new(FutureMutex::new(Some(start_tx)));

    let process = {
        let completed = completed.clone();
        move |id: u32, token: CancellationToken| {
            let completed = completed.clone();
            let notify_tx = notify_tx.clone();
            let gate_rx_shared = gate_rx_shared.clone();
            let start_tx_shared = start_tx_shared.clone();
            async move {
                if let Some(tx) = start_tx_shared.lock().await.take() {
                    tx.unbounded_send(()).ok();
                }
                if let Some(mut rx) = gate_rx_shared.lock().await.take() {
                    rx.next().await;
                }
                if !token.is_cancelled() {
                    completed.lock().await.push(id);
                    notify_tx.unbounded_send(()).ok();
                }
                Ok::<(), Err>(())
            }
        }
    };

    spawn(async move {
        rx.subscribe_latest(process, |_| {}, None).await.unwrap();
    });

    // Act
    tx.unbounded_send(1)?;
    start_rx.next().await.unwrap();
    for i in 2..=5 {
        tx.unbounded_send(i)?;
    }
    for _ in 1..=5 {
        pulled_rx.next().await.unwrap();
    }
    gate_tx.unbounded_send(())?;
    notify_rx.next().await.unwrap();
    notify_rx.next().await.unwrap();

    // Assert
    assert_eq!(*completed.lock().await, vec![1, 5]);

    Ok(())
}

```

## Operators

Every operator is an extension trait on a stream of `StreamItem`s; its rustdoc on
[docs.rs](https://docs.rs/fluxion-rx) is its reference -- behaviour, errors, emitted timestamp, runtimes and an example.

| group | operators |
|---|---|
| combining | `ordered_merge`, `merge_with`, `combine_latest`, `with_latest_from`, `start_with` |
| filtering | `filter_ordered`, `take_items`, `skip_items`, `distinct_until_changed`, `distinct_until_changed_by` |
| gating | `take_latest_when`, `emit_when`, `take_while_with`, `sample_ratio` |
| transforming | `map_ordered`, `scan_ordered`, `combine_with_previous`, `window_by_count` |
| utility | `tap`, `on_error`, `partition`, `share` |
| time | `debounce`, `throttle`, `sample`, `delay`, `timeout` |
| execution | `subscribe`, `subscribe_latest` |

All 29 run on tokio, smol, async-std and WASM; on Embassy, the three that spawn a task -- `partition`, `share` and
`subscribe_latest` -- are absent.

## Documentation

- **Guides**, each with examples that run as doc tests:
  [timestamps and ordering](docs/guides/timestamps-and-ordering.md), [errors](docs/guides/errors.md),
  [runtimes](docs/guides/runtimes.md) and [composing operators](docs/guides/composing-operators.md); and
  [migrating from 0.8 to 0.9](docs/guides/migrating-to-0.9.md).
- **[Architecture decisions](docs/ADRs/README.md)**: why fluxion is built the way it is.
- **The crates**: [fluxion-core](fluxion-core/README.md), the traits and types with no runtime, and
  [fluxion-test-utils](fluxion-test-utils/README.md), the test helpers.
- **[CHANGELOG](CHANGELOG.md)** and **[ROADMAP](docs/ROADMAP.md)**.
- **[Benchmarks](https://umbgtt10.github.io/fluxion/benchmarks/)**, published on demand.

## Examples

Four applications, each its own crate under [`examples/`](examples/); `cargo xtask examples` runs them all, and
`just stage2` runs that.

- **[stream-aggregation](examples/stream-aggregation/)**: three producers with their own timestamps, combined into
  one pipeline.
- **[legacy-integration](examples/legacy-integration/)**: sources with no timestamps, stamped where they enter and
  folded into a repository with `merge_with`.
- **[wasm-dashboard](examples/wasm-dashboard/)**: the time operators in a browser, through WebAssembly.
- **[embassy-sensors](examples/embassy-sensors/)**: three sensor streams on Embassy, `no_std`, run under QEMU.

## Development

`just stage1` runs formatting, lints, the builds and every test under every runtime; `just stage2` runs every
example and the house tools; `just stage3` runs the benchmarks. CI runs stage 1 on Linux, Windows and macOS, and stage 2 on Linux.
[CONTRIBUTING.md](CONTRIBUTING.md) lists the tools each stage needs.

## License

Apache License, Version 2.0: see [LICENSE](LICENSE). To report a vulnerability, see [SECURITY.md](SECURITY.md).

## Author

**Name:** Umberto Gotti

**Email:** umberto.gotti@umbertogotti.dev

**Twitter:** https://x.com/GottiUmberto

**LinkedIn:** www.linkedin.com/in/umberto-gotti-85346b48


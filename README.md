# Fluxion

[![CI](https://github.com/umbgtt10/fluxion/actions/workflows/ci.yml/badge.svg)](https://github.com/umbgtt10/fluxion/actions/workflows/ci.yml)
[![Documentation](https://docs.rs/fluxion-rx/badge.svg)](https://docs.rs/fluxion-rx)
[![codecov](https://codecov.io/gh/umbgtt10/fluxion/branch/main/graph/badge.svg)](https://codecov.io/gh/umbgtt10/fluxion)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)
[![Crates.io](https://img.shields.io/crates/v/fluxion-rx.svg)](https://crates.io/crates/fluxion-rx)
[![Downloads](https://img.shields.io/crates/d/fluxion-rx.svg)](https://crates.io/crates/fluxion-rx)

[![Tokio](https://img.shields.io/badge/runtime-tokio-brightgreen.svg)](https://tokio.rs/)
[![smol](https://img.shields.io/badge/runtime-smol-blue.svg)](https://github.com/smol-rs/smol)
[![async-std](https://img.shields.io/badge/runtime-async--std-orange.svg)](https://async.rs/)
[![WASM](https://img.shields.io/badge/runtime-wasm-purple.svg)](https://webassembly.org/)
[![Embassy](https://img.shields.io/badge/runtime-embassy-red.svg)](https://embassy.dev/)

Fluxion-rx is a 100% Rust-idiomatic reactive streams library with temporal ordering guarantees, supporting **5 async runtimes** (Tokio, smol, async-std, WASM, Embassy) through a unified API. It emphasizes correctness and reliability, backed by 990+ comprehensive tests, a 10.8:1 test-to-code ratio, zero warnings, zero unwraps, and no unsafe code. The library includes comprehensive performance benchmarks, is published on crates.io, and demonstrates production-quality Rust engineering.

**📊 [See why Fluxion sets new standards for quality →](docs/history/PITCH.md)**

## Table of Contents
- [Features](#features)
- [Independent Code Reviews](#-independent-code-reviews)
- [Quick Start](#quick-start)
- [Core Concepts](#core-concepts)
- [Documentation](#documentation)
- [Development](#development)

## Features

- 🔄 **Rx-Style Operators**: 27 implemented operators (42 total planned) - Familiar reactive programming patterns (`combine_latest`, `with_latest_from`, `ordered_merge`, `share`, `partition`, `tap`, etc.)
- ⏱️ **Temporal Ordering**: Guaranteed ordering semantics via `Timestamped` trait
- ⚡ **Async Execution**: Efficient async processing with `subscribe` and `subscribe_latest`
- 🌐 **Multi-Runtime Support**: Works with Tokio (default), smol, WebAssembly (WASM), Embassy (embedded), and async-std (deprecated) via Timer trait abstraction
- 🔌 **True Runtime Abstraction**: Zero-config for Tokio users, optional runtime selection supporting smol, WASM, Embassy, and async-std with automatic dead code elimination - never think about spawn/timer APIs again
- 🛡️ **Type-Safe Error Handling**: Comprehensive error propagation with `StreamItem<T>` and composable `on_error` operator - see the [Error Handling Guide](docs/ERROR-HANDLING.md)
- 📚 **Excellent Documentation**: Detailed guides, examples, and API docs
- ✅ **Well Tested**: 990+ tests with comprehensive coverage (Tokio + WASM + Smol + async-std + Embassy)
- ⚡ **Embassy Support**: 24/27 operators work on embedded/no_std targets. 3 operators (subscribe_latest, partition, share) fundamentally incompatible due to static task allocation model. See [Operator Summary](docs/FLUXION_OPERATOR_SUMMARY.md#runtime-support-matrix) for details.

### 📋 Independent Code Reviews

- **[CHATGPT](docs/history/assessments/ASSESSMENT_CHATGPT.md)**
- **[GEMINI](docs/history/assessments/ASSESSMENT_GEMINI.md)**
- **[CLAUDE](docs/history/assessments/ASSESSMENT_CLAUDE.md)**

### 📋 Other Assesssments

- **[Ordering](docs/history/assessments/ORDERED-MERGE-VS-SELECT-ALL-PERFORMANCE-COMPARISON.md)**

### 📋 Benchmarks

[📊 View Benchmark Results](https://umbgtt10.github.io/fluxion/benchmarks/)

## Quick Start

Add Fluxion to your `Cargo.toml`:

```toml
[dependencies]
fluxion-rx = "0.8.0"
fluxion-test-utils = "0.8.0"
tokio = { version = "1.49.0", features = ["full"] }
anyhow = "1.0.100"
```

### Runtime Selection (Optional)

Fluxion defaults to **Tokio** with zero configuration. To use alternative runtimes:

```toml
# Use smol instead of tokio
fluxion-rx = { version = "0.8.0", default-features = false, features = ["runtime-smol"] }

# Use async-std (deprecated but supported)
fluxion-rx = { version = "0.8.0", default-features = false, features = ["runtime-async-std"] }

# Use Embassy for embedded/no_std + alloc (requires manual timer trait implementation)
fluxion-rx = { version = "0.8.0", default-features = false, features = ["runtime-embassy"] }

# WASM support is automatic when compiling for wasm32 target
# cargo build --target wasm32-unknown-unknown
```

**Benefits:**
- ✅ **Zero overhead**: Unused runtimes are completely excluded from compilation
- ✅ **No abstraction leakage**: Never write `tokio::spawn` or deal with timer APIs
- ✅ **Cross-platform**: Same code works on native, WASM, and embedded (Embassy)
- ✅ **Flexible choice**: Tokio, smol, async-std, WASM runtime, or Embassy for `no_std`

**Note:** Embassy requires `no_std` + `alloc` and manual timer trait implementation. See [the time module's guide](docs/modules/time.md) for details.

### Basic Usage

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

### Chaining Multiple Operators

Fluxion operators can be chained to create complex processing pipelines. Here a complete example:

**Dependencies:**
```toml
[dependencies]
fluxion-rx = "0.8.0"
fluxion-test-utils = "0.8.0"
tokio = { version = "1.49.0", features = ["full"] }
anyhow = "1.0.100"
```

**Example: `combine_latest -> filter_ordered` - Sampling on Trigger Events**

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

### Stateful, Builder-like Stream Merging

The `merge_with` operator enables elegant stateful stream processing by merging multiple event streams into a single state object. Perfect for repository patterns and event sourcing:

**Dependencies:**
```toml
[dependencies]
fluxion-rx = "0.8.0"
fluxion-test-utils = "0.8.0"
tokio = { version = "1.49.0", features = ["full"] }
anyhow = "1.0.100"
```

**Example: Event Sourcing with Repository Pattern**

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

## Core Concepts

### 📚 Operator Documentation

- **[All Operators](docs/FLUXION_OPERATOR_SUMMARY.md)** - Complete operator reference
- **[Error Handling](docs/ERROR-HANDLING.md)** - Complete guide with `on_error` patterns
- **[on_error Operator](docs/FLUXION_OPERATOR_SUMMARY.md#on_error)** - Detailed specification and examples
- **[Operators Roadmap](docs/FLUXION_OPERATORS_ROADMAP.md)** - Planned future operators

### Stream Operators

**Combining Streams:**
- `combine_latest` - Emit when any stream emits, with latest from all
- `with_latest_from` - Sample secondary streams on primary emission
- `ordered_merge` - Merge multiple streams preserving temporal order

**Filtering & Gating:**
- `emit_when` - Gate emissions based on a filter condition
- `take_latest_when` - Sample stream on trigger events
- `take_while_with` - Emit while condition holds

**Transformation:**
- `combine_with_previous` - Pair consecutive values
- `map_ordered` - Transform while preserving order
- `filter_ordered` - Filter while preserving order

**Error Handling:**
- `on_error` - Selectively consume or propagate errors (Chain of Responsibility)

### Async Execution

**Sequential Processing:**

**Dependencies:**
```toml
[dependencies]
fluxion-rx = "0.8.0"
tokio = { version = "1.49.0", features = ["full"] }
anyhow = "1.0.100"
tokio-stream = "0.1.18"
```

**Example:**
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

**Latest-Value Processing (with auto-cancellation):**

**Dependencies:**
```toml
[dependencies]
fluxion-rx = "0.8.0"
tokio = { version = "1.49.0", features = ["full"] }
anyhow = "1.0.100"
tokio-stream = "0.1.18"
```

**Example:**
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

## Documentation

### 📚 Guides

- **[Integration Guide](INTEGRATION.md)** - Learn the three patterns for integrating events (intrinsic, extrinsic, wrapper ordering)
- **[Error Handling Guide](docs/ERROR-HANDLING.md)** - Comprehensive guide to error propagation and recovery strategies
- **[ADR-0017: Locking, spawning and channels in `Runtime`](docs/ADRs/0017-locking-spawning-and-channels-in-runtime.md)** - the proposed runtime abstraction, for 0.11

### 📦 Module and Crate Documentation

`fluxion-rx`, by module:

- **[`fluxion_rx::stream`](docs/modules/stream.md)** - Stream operators and composition patterns
- **[`fluxion_rx::time`](docs/modules/time.md)** - Time-based operators (delay, debounce, throttle, sample, timeout)
- **[`fluxion_rx::runtime`](docs/modules/runtime.md)** - Runtime abstraction for multi-platform support (Tokio, smol, async-std, WASM, Embassy) and `FluxionTask`
- **[`fluxion_rx::exec`](docs/modules/exec.md)** - Async execution and subscription utilities
- **[`fluxion_rx::ordered_merge`](docs/modules/ordered_merge.md)** - Generic ordered merging

The other crates:

- **[fluxion-core](fluxion-core/README.md)** - Core traits, types, and utilities
- **[fluxion-test-utils](fluxion-test-utils/README.md)** - Testing helpers and fixtures

### 💡 Complete Examples

#### WASM Dashboard (Browser Visualization)

The **[wasm-dashboard](examples/wasm-dashboard/)** example demonstrates reactive stream operators in a browser environment:

- **Live visualization**: Real-time display of 9 streams (3 sensors + 1 combined + 5 time operators)
- **Four-layer architecture**: Source → Processing → Orchestration → UI with trait boundaries
- **Time-based operators**: Debounce, delay, sample, throttle, and timeout in action
- **Pure orchestrator**: Generic `DashboardOrchestrator` depends only on abstractions
- **WASM integration**: Rust streams compiled to WebAssembly with web-sys DOM manipulation

**Why this example matters:**
- Visual demonstration of operator behavior with real-time feedback
- Shows dependency inversion and trait-based design patterns
- Demonstrates WASM-compatible timer implementations
- Serves as educational tool for understanding reactive stream transformations

Run it with: `.\scripts\run-dashboard.ps1` (from `examples/wasm-dashboard/`)

#### Stream Aggregation (Intrinsic Timestamps)

The **[stream-aggregation](examples/stream-aggregation/)** example demonstrates production-ready patterns with intrinsic timestamps:

- **Real-world architecture**: 3 producers, 1 aggregator, 1 consumer
- **Ordered stream combining**: Merges sensor readings, metrics, and system events
- **Type-safe transformations**: Uses `UnboundedReceiverExt` for elegant type erasure
- **Graceful shutdown**: Proper cleanup with `CancellationToken`
- **Error handling**: Demonstrates best practices throughout

**Why this example matters:**
- Shows how all the pieces fit together in a realistic application
- Demonstrates the `into_fluxion_stream()` pattern for combining heterogeneous streams
- Illustrates proper resource management and cancellation
- Serves as a template for building your own event processing systems

Run it with: `cargo run --bin rabbitmq_aggregator`

#### Legacy Integration (Wrapper Pattern)

The **[legacy-integration](examples/legacy-integration/)** example demonstrates integrating legacy systems using the wrapper pattern:

- **Wrapper pattern**: Add timestamps at system boundaries for sources without intrinsic ordering
- **Multiple data sources**: Database (JSON), Message Queue (XML), File Watcher (CSV)
- **Stateful aggregation**: Uses `merge_with` for repository pattern with shared state
- **Heterogeneous streams**: Unifies different event types into single aggregated stream
- **Real-time analytics**: Order tracking with live statistics and event counting
- **Graceful shutdown**: Ctrl+C handling and 1-minute auto-timeout

**Why this example matters:**
- Shows how to integrate legacy systems that lack intrinsic timestamps
- Demonstrates the adapter pattern for adding temporal ordering at boundaries
- Uses `merge_with` to build stateful repository aggregation
- Illustrates processing events with `subscribe` and cancellation tokens

Run it with: `cargo run --bin legacy-integration`

#### Embassy Sensors (Embedded no_std)

The **[embassy-sensors](examples/embassy-sensors/)** example demonstrates Fluxion in a pure `no_std` embedded environment:

- **Pure no_std**: Runs without standard library on ARM Cortex-M4F
- **Embassy runtime**: Async embedded runtime with custom SysTick timer driver
- **Sensor fusion**: Three concurrent sensor streams (temperature, pressure, humidity)
- **Stateful aggregation**: Uses `merge_with` to combine sensor readings
- **Time operators**: Debounce, throttle, sample, window_by_count all working
- **QEMU emulation**: No physical hardware needed for testing

**Why this example matters:**
- Proves Fluxion works in resource-constrained embedded environments
- Demonstrates custom timer trait implementation for new runtimes
- Shows reactive stream processing patterns for IoT/embedded applications
- Validates `no_std` + `alloc` compatibility with 64KB heap

Run it with: `.\scripts\run_qemu.ps1` (from `examples/embassy-sensors/`)

### 🔧 API Documentation

Generate and browse full API documentation:

```bash
cargo doc --no-deps --open
```

Or for one crate:
```bash
cargo doc --package fluxion-rx --open
cargo doc --package fluxion-core --open
```

## Development

### Prerequisites

- Rust toolchain (version pinned in `rust-toolchain.toml`)
- Cargo

### Building

```bash
# The gates CI runs, on any OS
just stage1   # formatting, lints, builds and every test, under every runtime
just stage2   # the house tools, cargo-shear and cargo-deny
```

See [CONTRIBUTING.md](CONTRIBUTING.md) for the tools each stage needs.

### Workspace Structure

This repository is a Cargo workspace of three crates, and the gates' own `xtask`:

- **[fluxion-rx](fluxion/README.md)** - The library: the `stream`, `time`, `exec`, `runtime` and `ordered_merge` modules
- **[fluxion-core](fluxion-core/README.md)** - Core traits, types, and utilities, with no runtime
- **[fluxion-test-utils](fluxion-test-utils/README.md)** - Test helpers and fixtures

See [the module guides](docs/modules/) for each module's documentation.

### Development Notes

- All clippy, formatting, and documentation warnings are treated as errors in CI
- Use `just coverage` to collect code coverage locally (requires `cargo-llvm-cov`)
- See [ROADMAP.md](ROADMAP.md) for planned features and release schedule

## Project Status

**Current Version:** 0.8.0

- ✅ Published to crates.io
- ✅ Core functionality complete
- ✅ Comprehensive test coverage
- ✅ Error propagation and handling implemented
- 📝 Documentation complete for current features

See [ROADMAP.md](ROADMAP.md) for details on the path to 1.0.0.

## Contributing

Contributions are welcome! Please see [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

Before submitting a PR:
1. Run tests: `cargo test --workspace`
2. Run clippy: `cargo clippy --workspace -- -D warnings`
3. Format code: `cargo fmt --all`
4. Update documentation if needed

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE) for details.

## Acknowledgments

Inspired by ReactiveX and other reactive programming libraries, with a focus on Rust's safety and performance characteristics.

## Security

All commits and releases are **GPG signed**.

**Key ID:** `5729DA194B0929542BF79074C2A11DED229A1E51`

**Fingerprint:** `5729 DA19 4B09 2954 2BF7 9074 C2A1 1DED 229A 1E51`

![GPG Verified](https://img.shields.io/badge/GPG-Verified-success)

## Author

**Name:** Umberto Gotti

**Email:** umberto.gotti@umbertogotti.dev

**Twitter:** https://x.com/GottiUmberto

**LinkedIn:** www.linkedin.com/in/umberto-gotti-85346b48


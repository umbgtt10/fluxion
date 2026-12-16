# `fluxion_rx::time`

Runtime-agnostic time-based operators for [`fluxion_rx::stream`](stream.md).

This module provides time-based operators (`delay`, `debounce`, `throttle`, `sample`, `timeout`) that work with every
supported async runtime. An item carries its runtime in its type: `InstantTimestamped<T, R>` wraps a value with
`R::Instant`, the runtime's monotonic instant, and the operators sleep on the runtime's timer. No operator takes a
timer: each takes a `Duration`.

## Runtime Support

The runtime is a feature of `fluxion-rx`. Its timer is in `fluxion_rx::runtime::impls`, its item type here:

| feature | timer | item type |
|---|---|---|
| `runtime-tokio` (default) | `impls::tokio::tokio_timer::TokioTimer` | `TokioTimestamped<T>` |
| `runtime-smol` | `impls::smol::smol_timer::SmolTimer` | `SmolTimestamped<T>` |
| `runtime-async-std` ⚠️ unmaintained | `impls::async_std::async_std_timer::AsyncStdTimer` | `AsyncStdTimestamped<T>` |
| `runtime-wasm` | `impls::wasm::wasm_timer::WasmTimer` | `WasmTimestamped<T>` |
| `runtime-embassy` (`no_std` + `alloc`) | `impls::embassy::embassy_timer::EmbassyTimer` | `EmbassyTimestamped<T>` |

The operators run on `DefaultRuntime` (`fluxion_rx::time::default_runtime::DefaultRuntime`), the first of tokio, smol, async-std,
Embassy and WASM that the features switch on; their items carry its instant.

> ⚠️ **Note:** async-std has been discontinued (RUSTSEC-2025-0052, Aug 2024).
> The implementation is kept for compatibility with existing projects only.
> New projects should use tokio or smol runtimes instead.

## Why This Module Exists

Fluxion's core design is **timestamp-agnostic**: operators in `fluxion_rx::stream` work with any type implementing the `HasTimestamp` trait, regardless of the underlying timestamp representation (u64 counters, DateTime, custom types, etc.). This flexibility is a core strength.

However, **time-based operators** like `delay`, `debounce`, `throttle`, and `timeout` inherently need to:
1. **Perform arithmetic on timestamps** (e.g., "add 100ms to this timestamp")
2. **Sleep asynchronously** for specific durations
3. **Support different async runtimes** (Tokio, async-std, smol)

The runtime abstraction solves all three: each runtime brings its instant type and its timer, and the operators use them through the `Runtime` and `Timer` traits.

### The Two Timestamp Approaches

**1. Counter-Based (fluxion-test-utils)**
- **Type**: `Sequenced<T>` with `u64` timestamps
- **Use case**: Testing, simulation, reproducible scenarios
- **Operators**: All core operators in `fluxion_rx::stream`
- **Advantage**: Deterministic, no time dependencies, fast

**2. Real-Time Based (`fluxion_rx::time`)**
- **Type**: `InstantTimestamped<T, R: Runtime>` with the runtime's `Instant` type
- **Use case**: Production systems, real-world scheduling, monotonic time
- **Operators**: Time-based operators (`delay`, `debounce`, `throttle`, `sample`, `timeout`)
- **Advantage**: Monotonic time, duration arithmetic, runtime flexibility

### Why Not Merge These?

Keeping `fluxion_rx::stream` timestamp-agnostic means:
- ✅ **Minimal dependencies**: Core stream operators have no runtime dependencies
- ✅ **Flexible timestamp types**: You can use custom timestamp representations
- ✅ **Faster compile times**: Time operators are optional and lightweight
- ✅ **Testing independence**: Counter-based timestamps for deterministic tests
- ✅ **Runtime flexibility**: Choose your async runtime via feature flags

## Operators

Each operator is an extension trait of its own, takes a `Duration`, and sleeps on the timer of `DefaultRuntime`:

- **`delay(duration)`** (`DelayExt`) - Delays each emission by a specified duration
- **`debounce(duration)`** (`DebounceExt`) - Emits values only after a quiet period
- **`throttle(duration)`** (`ThrottleExt`) - Emits a value and then ignores subsequent values for a duration
- **`sample(duration)`** (`SampleExt`) - Emits the most recent value within periodic time intervals
- **`timeout(duration)`** (`TimeoutExt`) - Errors if no emission within duration

## Quick Reference Table

| Operator | Purpose | Behavior | Use Case |
|----------|---------|----------|----------|
| [`delay`](#delay) | Time-shift emissions | Delays each item by duration, errors pass through | Artificial delays, scheduling |
| [`debounce`](#debounce) | Trailing debounce | Emits after quiet period, resets on new value | Search input, button debouncing |
| [`throttle`](#throttle) | Leading throttle | Emits first, ignores subsequent for duration | Rate limiting, scroll/resize handlers |
| [`sample`](#sample) | Periodic sampling | Emits latest value at intervals | Downsampling high-frequency streams |
| [`timeout`](#timeout) | Watchdog timer | Errors if no emission within duration | Network reliability, health checks |

### Operator Details

#### `delay`
**Delays each emission by a specified duration**

```rust
use fluxion_rx::time::delay::delay_ext::DelayExt;
use std::time::Duration;

let delayed = stream.delay(Duration::from_millis(100));
```

- Each item delayed independently
- Errors pass through immediately (no delay)
- Preserves temporal ordering
- **Use when**: Adding artificial delays, scheduling emissions

#### `debounce`
**Emits only after a period of inactivity (trailing)**

```rust
use fluxion_rx::time::debounce::debounce_ext::DebounceExt;
use std::time::Duration;

let debounced = stream.debounce(Duration::from_millis(500));
```

- Emits latest value after quiet period
- Timer resets on each new value
- Pending value emitted when stream ends
- Errors pass through immediately
- **Use when**: Search-as-you-type, button debouncing, rate limiting user actions

#### `throttle`
**Rate-limits emissions (leading)**

```rust
use fluxion_rx::time::throttle::throttle_ext::ThrottleExt;
use std::time::Duration;

let throttled = stream.throttle(Duration::from_millis(100));
```

- Emits first value immediately
- Ignores subsequent values for duration
- Then accepts next value and repeats
- Errors pass through immediately
- **Use when**: Scroll/resize handlers, API rate limiting, UI event throttling

#### `sample`
**Samples stream at periodic intervals**

```rust
use fluxion_rx::time::sample::sample_ext::SampleExt;
use std::time::Duration;

let sampled = stream.sample(Duration::from_millis(100));
```

- Emits most recent value within each interval
- No emission if no value in interval
- Errors pass through immediately
- **Use when**: Downsampling sensors, periodic snapshots, metrics aggregation

#### `timeout`
**Errors if no emission within duration**

```rust
use fluxion_rx::time::timeout::timeout_ext::TimeoutExt;
use std::time::Duration;

let with_timeout = stream.timeout(Duration::from_secs(30));
```

- Monitors time between emissions
- Emits `FluxionError::TimeoutError("Timeout")` if exceeded
- Timer resets on each emission (value or error)
- Stream terminates on timeout
- **Use when**: Watchdog timers, network reliability, health checks

## Quick Start Example

```rust
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::runtime::impls::tokio::tokio_timer::TokioTimer;
use fluxion_rx::runtime::timer::Timer;
use fluxion_rx::time::debounce::debounce_ext::DebounceExt;
use fluxion_rx::time::throttle::throttle_ext::ThrottleExt;
use fluxion_rx::time::tokio_timestamped::TokioTimestamped;
use futures::channel::mpsc;
use futures::StreamExt;
use std::time::Duration;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let (tx, rx) = mpsc::unbounded::<TokioTimestamped<u32>>();
    let timer = TokioTimer;

    let mut stream = Box::pin(
        rx.map(StreamItem::Value)
            .debounce(Duration::from_millis(100))
            .throttle(Duration::from_millis(200)),
    );

    tx.unbounded_send(TokioTimestamped::new(42, timer.now()))?;
    tx.unbounded_send(TokioTimestamped::new(100, timer.now()))?;
    drop(tx);

    while let Some(item) = stream.next().await {
        println!("{item:?}");
    }
    Ok(())
}
```

## Seamless Operator Chaining

**Key insight**: Operators from both modules chain seamlessly because they all work with streams where
`S: Stream<Item = StreamItem<T>>` and `T: HasTimestamp`.

The only requirement is that your stream items implement `HasTimestamp` with a compatible timestamp type:
- **Core operators** (`map_ordered`, `filter_ordered`, `combine_latest`, etc.) work with **any** timestamp type
- **Time operators** (`delay`, `debounce`, etc.) work with items timestamped by `DefaultRuntime`'s instant, as
  `InstantTimestamped<T, DefaultRuntime>` is

### Example: Mixing Operators

```rust
use fluxion_rx::stream::distinct_until_changed::distinct_until_changed_ext::DistinctUntilChangedExt;
use fluxion_rx::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::time::debounce::debounce_ext::DebounceExt;
use fluxion_rx::time::delay::delay_ext::DelayExt;
use std::time::Duration;

let stream = source_stream
    // Time operator
    .debounce(Duration::from_millis(100))

    // Core operators work seamlessly
    .filter_ordered(|item| *item > 50)
    .map_ordered(|item| item * 2)

    // Back to time operator
    .delay(Duration::from_millis(50))

    // More core operators
    .distinct_until_changed();
```

**This works because:**
1. `debounce` returns `impl Stream<Item = StreamItem<TokioTimestamped<T>>>`
2. Core operators like `filter_ordered` accept **any** stream where items implement `HasTimestamp`
3. The timestamp type (the runtime's `Instant`) is preserved through the chain
4. `delay` can then use it again because the type is still `InstantTimestamped<T, R>`

### When to Use Each Module

**Use `fluxion_rx::stream` (core operators) when:**
- You need ordering, combining, filtering, transformation
- You want timestamp-agnostic code
- You're testing with counter-based timestamps (`Sequenced<T>`)

**Use `fluxion_rx::time` (time operators) when:**
- You need real-world time-based behavior (`delay`, `debounce`, etc.)
- You're working with production event streams requiring monotonic time
- You need duration arithmetic without system clock dependencies

**Use both together when:**
- You need time-based rate limiting **plus** complex stream transformations
- You want to debounce user input, then combine it with other streams
- You're building real-world reactive systems with temporal constraints

## Usage with Different Runtimes

The code is the same on every runtime: the item type and the timer name the runtime.

```rust
use fluxion_rx::runtime::impls::smol::smol_timer::SmolTimer;
use fluxion_rx::runtime::timer::Timer;
use fluxion_rx::time::debounce::debounce_ext::DebounceExt;
use fluxion_rx::time::smol_timestamped::SmolTimestamped;
use std::time::Duration;

let timer = SmolTimer;
let debounced = source_stream.debounce(Duration::from_millis(100));
let item = SmolTimestamped::new(my_value, timer.now());
```

**smol:**
- Uses `async-io` for its timer (shared with async-std), and `std::time::Instant`
- Tested with `cargo test -p fluxion-rx --features runtime-smol --no-default-features`, in single- and
  multi-threaded modes, part of `just runtimes`

**async-std** ⚠️ unmaintained (RUSTSEC-2025-0052): the same as smol, on `async_io::Timer`; kept for existing projects,
and may be removed if its use dies out.

**WASM:**
- Uses `gloo-timers` for async sleep (Node.js and browsers); `WasmInstant` reads `js_sys::Date::now()`
- Tested under Node.js with `cargo xtask wasm` (`just wasm`), part of stage 1

**Embassy (`no_std` + `alloc`):**
- Uses `embassy_time` for its timer and instant; the application's HAL provides the time driver
- The same operators as every other runtime; `partition`, `share` and `subscribe_latest` are absent, since they spawn
  tasks
- Tested on the host under `embassy-executor` with embassy-time's std driver, on nightly
  (`cargo +nightly test -p fluxion-rx --features runtime-embassy --no-default-features`, part of `just runtimes`);
  the [embassy-sensors example](../../examples/embassy-sensors/) runs under QEMU

## The Runtime and Timer Traits

A runtime is a `Runtime` (`fluxion_rx::runtime::runtime::Runtime`): its mutex, its timer and its instant. Its timer is a
`Timer` (`fluxion_rx::runtime::timer::Timer`):

```rust
use fluxion_rx::runtime::timer::Timer;
use std::time::{Duration, Instant};

#[derive(Clone, Debug, Default)]
pub struct MyTimer;

impl Timer for MyTimer {
    type Sleep = MySleep;
    type Instant = Instant;

    fn sleep_future(&self, duration: Duration) -> Self::Sleep {
        my_runtime::sleep(duration)
    }

    fn now(&self) -> Self::Instant {
        Instant::now()
    }
}
```

The operators are implemented for `DefaultRuntime` only: a new runtime is a new module of `runtime::impls`, a feature,
and a line of `DefaultRuntime`'s selection, inside fluxion-rx.

## InstantTimestamped vs Sequenced

| Feature | `Sequenced<T>` (test-utils) | `InstantTimestamped<T, R>` (`fluxion_rx::time`) |
|---------|----------------------------|------------------------------------------|
| **Timestamp Type** | `u64` (counter) | `R::Instant` (runtime's instant) |
| **Crate** | `fluxion-test-utils` | `fluxion-rx` |
| **Use Case** | Testing, simulation | Production, real time |
| **Time Operators** | ❌ No | ✅ Yes |
| **Core Operators** | ✅ Yes | ✅ Yes |
| **Deterministic** | ✅ Yes | ❌ No (monotonic) |
| **Duration Math** | ❌ No | ✅ Yes |
| **Runtime Support** | N/A | Tokio, smol, WASM, Embassy, async-std (deprecated) |

## Requirements

- The Rust toolchain in `rust-toolchain.toml`; nightly for the Embassy tests
- A runtime feature (`runtime-tokio` is on by default)
- No time dependency beyond the chosen runtime's

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](../../LICENSE) for details.

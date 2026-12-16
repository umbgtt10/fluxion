# `fluxion_rx::runtime`

> **Part of [Fluxion](../../README.md)** - A reactive stream processing library for Rust

Runtime abstraction layer enabling Fluxion to work across multiple async runtimes and platforms (Tokio, smol, async-std, WASM, Embassy).

## Overview

`fluxion_rx::runtime` provides the core abstractions that allow Fluxion operators to work seamlessly across different async runtimes without code changes. It includes:

- **`Runtime` trait** (`fluxion_rx::runtime::runtime::Runtime`) - a runtime's mutex, timer and instant types
- **`Timer` trait** (`fluxion_rx::runtime::timer::Timer`) - runtime-agnostic sleep and instant operations
- **`MutexLike` trait** (`fluxion_rx::runtime::mutex_like::MutexLike`) - the mutex a runtime shares state through
- **Runtime implementations** (`fluxion_rx::runtime::impls`) - one runtime and timer for each of 5 runtimes
- **`FluxionTask`** (`fluxion_rx::runtime::fluxion_task::FluxionTask`) - a cancellable task spawned on the runtime the features pick

## Supported Runtimes

| Runtime | Feature Flag | Platform Support | Thread Safety |
|---------|-------------|------------------|---------------|
| **Tokio** | `runtime-tokio` (default) | Native (std) | Multi-threaded |
| **smol** | `runtime-smol` | Native (std) | Multi-threaded |
| **async-std** | `runtime-async-std` | Native (std) | Multi-threaded (⚠️ deprecated) |
| **WASM** | `runtime-wasm` | Browser (`wasm32`, std) | Single-threaded |
| **Embassy** | `runtime-embassy` | Embedded (no_std, alloc) | Single-threaded |

⚠️ **Note:** async-std is unmaintained (RUSTSEC-2025-0052). Use Tokio or smol for new projects.

## Features

### Timer Trait

The `Timer` trait provides runtime-agnostic time operations:

```rust
pub trait Timer: Clone + Send + Sync + Debug + 'static {
    type Sleep: Future<Output = ()>;

    type Instant: Copy
        + Debug
        + Ord
        + Send
        + Sync
        + Add<Duration, Output = Self::Instant>
        + Sub<Duration, Output = Self::Instant>
        + Sub<Self::Instant, Output = Duration>;

    fn sleep_future(&self, duration: Duration) -> Self::Sleep;

    fn now(&self) -> Self::Instant;
}
```

**Key Benefits:**
- Zero-cost abstraction (compiles to direct runtime calls)
- Type-safe instant handling
- No runtime overhead

### Runtime Trait

A runtime names its mutex, its timer and its instant:

```rust
pub trait Runtime: 'static {
    type Mutex<T: ?Sized>: MutexLike<T>;
    type Timer: Timer<Instant = Self::Instant> + Default;
    type Instant: Copy + Ord + Send + Sync + Debug;
}
```

### Runtime Implementations

Each runtime folder of `fluxion_rx::runtime::impls` exists only under its feature (`tokio` off `wasm32`, `wasm` on
`wasm32` only) and holds one file per type: its `Runtime` (`tokio::tokio_runtime::TokioRuntime`), its `Timer`
(`tokio::tokio_timer::TokioTimer`), and, where the runtime needs them, its sleep future (`smol::smol_sleep::SmolSleep`,
`async_std::async_std_sleep::AsyncStdSleep`) and its instant (`wasm::wasm_instant::WasmInstant`,
`embassy::embassy_instant::EmbassyInstant`):

#### TokioTimer (Multi-threaded, `runtime-tokio`)
```rust
use fluxion_rx::runtime::impls::tokio::tokio_timer::TokioTimer;
use fluxion_rx::runtime::timer::Timer;
use std::time::Duration;

#[tokio::main]
async fn main() {
    let timer = TokioTimer;
    let start = timer.now();
    timer.sleep_future(Duration::from_millis(100)).await;
    let elapsed = timer.now() - start;
    println!("Elapsed: {:?}", elapsed);
}
```

#### SmolTimer (Multi-threaded, `runtime-smol`)
```rust
use fluxion_rx::runtime::impls::smol::smol_timer::SmolTimer;
use fluxion_rx::runtime::timer::Timer;
use std::time::Duration;

fn main() {
    smol::block_on(async {
        let timer = SmolTimer;
        timer.sleep_future(Duration::from_millis(100)).await;
    });
}
```

#### WasmTimer (Browser, `runtime-wasm`, `wasm32` only)
```rust
use fluxion_rx::runtime::impls::wasm::wasm_timer::WasmTimer;
use fluxion_rx::runtime::timer::Timer;
use std::time::Duration;

async fn example() {
    let timer = WasmTimer;
    let start = timer.now();
    timer.sleep_future(Duration::from_millis(100)).await;
    let elapsed = timer.now() - start; // WasmInstant with millisecond precision
}
```

#### EmbassyTimer (Embedded, `runtime-embassy`)
```rust
use core::time::Duration;
use fluxion_rx::runtime::impls::embassy::embassy_timer::EmbassyTimer;
use fluxion_rx::runtime::timer::Timer;

// Embassy executor context
async fn sensor_task() {
    let timer = EmbassyTimer;
    loop {
        timer.sleep_future(Duration::from_secs(1)).await;
        // Read sensor...
    }
}
```

## Usage with Fluxion Time Operators

The Timer abstraction is used by the `fluxion_rx::time` operators (debounce, throttle, delay, sample, timeout). Each
takes only a duration: the timer is the one of `DefaultRuntime`, the runtime the features pick. See
[time.md](time.md).

```rust
use fluxion_rx::time::debounce::debounce_ext::DebounceExt;
use std::time::Duration;

let debounced = stream.debounce(Duration::from_millis(500));
```

## Feature Flags

```toml
[dependencies]
fluxion-rx = "0.8.0"

# Choose your runtime:
# Default: Tokio (no configuration needed)

# Alternative runtimes:
fluxion-rx = { version = "0.8.0", default-features = false, features = ["runtime-smol"] }
fluxion-rx = { version = "0.8.0", default-features = false, features = ["runtime-wasm"] }
fluxion-rx = { version = "0.8.0", default-features = false, features = ["runtime-embassy"] }
```

### Feature Combinations

- **`std`** - Enable standard library support (default)
- **`alloc`** - Enable allocator support for no_std
- **`runtime-tokio`** - Tokio runtime support (includes `std`, `parking_lot`)
- **`runtime-smol`** - smol runtime support (includes `std`, `parking_lot`, `async-io`)
- **`runtime-async-std`** - async-std runtime support (includes `std`, `parking_lot`, `async-io`)
- **`runtime-wasm`** - WASM runtime support (includes `std`, `parking_lot`, `gloo-timers`, `js-sys`)
- **`runtime-embassy`** - Embassy runtime support (includes `alloc`, `embassy-time`)

`DefaultRuntime` is the first of Tokio (off `wasm32`), smol, async-std, Embassy and WASM that the features enable.

## Architecture

### Multi-threaded Runtimes (Tokio, smol, async-std)

- Use `std::time::Instant` for timestamps
- Thread-safe, sharing state through `Arc<parking_lot::Mutex>`
- Spawning through `FluxionTask` (`fluxion_rx::runtime::fluxion_task`), on the runtime the features pick

### Single-threaded Runtimes (WASM, Embassy)

- Custom instant types (`WasmInstant`, `EmbassyInstant`)
- WASM shares state through `Arc<parking_lot::Mutex>`, Embassy through `Arc<spin::Mutex>`
- Embassy: Static task allocation, no dynamic spawning

## Implementation Details

### Timer Pattern

All time-based operators use a consistent pattern, generic over the runtime:

```rust
#[pin_project]
struct DebounceStream<S, T, R>
where
    S: Stream<Item = StreamItem<T>>,
    T: HasTimestamp<Timestamp = R::Instant>,
    R: Runtime,
{
    #[pin]
    stream: S,
    duration: Duration,
    pending_value: Option<StreamItem<T>>,
    #[pin]
    sleep: Option<<R::Timer as Timer>::Sleep>,
    stream_ended: bool,
}
```

This pattern enables:
- Zero-cost abstraction (monomorphization)
- Optimal memory layout
- Runtime-specific optimizations

### Instant Types

Each runtime has a custom `Instant` type implementing required traits:

- `Copy + Debug + Ord` - For comparison and debugging
- `Add<Duration>` / `Sub<Duration>` - For time arithmetic
- `Sub<Self, Output = Duration>` - For elapsed time calculation

## Examples

See the complete examples in the workspace:

- **[wasm-dashboard](../../examples/wasm-dashboard/)** - WASM timer in browser
- **[embassy-sensors](../../examples/embassy-sensors/)** - Embassy timer on ARM Cortex-M4F
- **[stream-aggregation](../../examples/stream-aggregation/)** - Tokio timer (default)

## Migration from Pre-0.8.0

If upgrading from versions before the dual trait bound system:

**Before (Tokio-only):**
```rust
use tokio::time::{sleep, Duration};
```

**After (Runtime-agnostic):**
```rust
use fluxion_rx::time::debounce::debounce_ext::DebounceExt;
use std::time::Duration;

// Timer selected by the runtime feature
let debounced = stream.debounce(Duration::from_millis(500));
```

No code changes needed - the timer abstraction is transparent!

## Advanced: Custom Timer Implementation

To add support for a new runtime, implement the `Timer` trait:

```rust
use fluxion_rx::runtime::timer::Timer;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, Default)]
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

The time operators are implemented for `DefaultRuntime` only: a new runtime is a new module of `runtime::impls`, a
feature, and a line of `DefaultRuntime`'s selection, inside fluxion-rx.

## Testing

Stage 1 tests every runtime implementation:

```bash
# Tokio (default), with the other std runtimes' features beside it
just tests

# fluxion-rx under smol, async-std and Embassy, each alone
just runtimes

# fluxion-rx compiled to WASM, tested under Node.js
just wasm

# All of stage 1
just stage1
```

## Performance

The `Timer` abstraction has **zero runtime overhead**:

- Monomorphization eliminates virtual dispatch
- Compiler optimizes timer calls to direct runtime functions
- No allocations on the hot path
- Optimal memory layout with `#[pin]` projections

## Documentation

- [Main Project README](../../README.md)
- [Time Operators Documentation](time.md)
- [Embassy Example](../../examples/embassy-sensors/README.md)
- [WASM Example](../../examples/wasm-dashboard/README.md)

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](../../LICENSE) for details.

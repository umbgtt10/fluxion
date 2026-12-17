# Timestamps and ordering

Every item in a fluxion pipeline carries its own timestamp, and the operators that combine streams order their
inputs by it. This guide shows how to stamp an item, what order a merge gives, and how the combining operators use
it. The decisions behind it are [ADR-0001](../ADRs/0001-ordering-by-a-one-slot-merge.md) and
[ADR-0002](../ADRs/0002-timestamps-belong-to-the-items.md).

## Stamping an item

fluxion never stamps an item: the producer does, where the item enters the pipeline. An item implements
`HasTimestamp` and `Timestamped`, and is `Clone + Debug + Ord + Unpin + 'static`; tests use `fluxion-test-utils`'
`Sequenced<T>`, stamped from a counter.

```rust
use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::timestamped::Timestamped;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Reading {
    at: u64,
    celsius: i32,
}

impl HasTimestamp for Reading {
    type Timestamp = u64;

    fn timestamp(&self) -> u64 {
        self.at
    }
}

impl Timestamped for Reading {
    type Inner = i32;

    fn with_timestamp(celsius: i32, at: u64) -> Self {
        Reading { at, celsius }
    }

    fn into_inner(self) -> i32 {
        self.celsius
    }
}

let reading = Reading::with_timestamp(21, 7);
assert_eq!(reading.timestamp(), 7);
assert_eq!(reading.into_inner(), 21);
```

## What order a merge gives

A merge holds one item per input stream. Of the items ready when it is polled, it emits the one with the smallest
timestamp, the lower input first on a tie. Two items sent in the wrong order therefore come out in the right one:

```rust
use async_channel::unbounded;
use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_rx::stream::into_fluxion_stream::into_fluxion_stream::IntoFluxionStream;
use fluxion_rx::stream::ordered_merge::ordered_stream_ext::OrderedStreamExt;
use fluxion_test_utils::helpers::unwrap_value;
use fluxion_test_utils::sequenced::Sequenced;
use futures::StreamExt;

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> anyhow::Result<()> {
let (billing_tx, billing) = unbounded::<Sequenced<&str>>();
let (shipping_tx, shipping) = unbounded::<Sequenced<&str>>();
let mut log = billing
    .into_fluxion_stream()
    .ordered_merge(vec![shipping.into_fluxion_stream()]);

billing_tx.try_send(Sequenced::with_timestamp("invoice sent", 2))?;
shipping_tx.try_send(Sequenced::with_timestamp("parcel packed", 1))?;

assert_eq!(*unwrap_value(log.next().await).value(), "parcel packed");
assert_eq!(*unwrap_value(log.next().await).value(), "invoice sent");
# Ok(())
# }
```

A merge never waits for a stream that has nothing ready. The order holds among the items ready together, not across
time: an item that arrives later with an earlier timestamp comes out after the ones already emitted.

```rust
use async_channel::unbounded;
use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_rx::stream::into_fluxion_stream::into_fluxion_stream::IntoFluxionStream;
use fluxion_rx::stream::ordered_merge::ordered_stream_ext::OrderedStreamExt;
use fluxion_test_utils::helpers::unwrap_value;
use fluxion_test_utils::sequenced::Sequenced;
use futures::StreamExt;

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> anyhow::Result<()> {
let (fast_tx, fast) = unbounded::<Sequenced<i32>>();
let (slow_tx, slow) = unbounded::<Sequenced<i32>>();
let mut merged = fast
    .into_fluxion_stream()
    .ordered_merge(vec![slow.into_fluxion_stream()]);

fast_tx.try_send(Sequenced::with_timestamp(50, 5))?;
assert_eq!(unwrap_value(merged.next().await).timestamp(), 5);

slow_tx.try_send(Sequenced::with_timestamp(30, 3))?;
assert_eq!(unwrap_value(merged.next().await).timestamp(), 3);
# Ok(())
# }
```

A merge stops polling a source once it has ended, so a source that must not be polled after its end needs no
`.fuse()`.

## Combining streams

`combine_latest`, `with_latest_from`, `emit_when`, `take_latest_when`, `take_while_with` and `merge_with` merge
their inputs this way, then keep each input's latest value. What they emit, and with which timestamp, is in each
operator's rustdoc under `# Timestamps`. Three common shapes:

Enrich each event with the latest context, through `with_latest_from`; nothing is emitted until the context has a
value:

```rust
use fluxion_rx::stream::with_latest_from::with_latest_from_ext::WithLatestFromExt;
use fluxion_test_utils::helpers::{test_channel, unwrap_value};
use fluxion_test_utils::sequenced::Sequenced;
use futures::StreamExt;

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> anyhow::Result<()> {
let (click_tx, clicks) = test_channel::<Sequenced<String>>();
let (theme_tx, themes) = test_channel::<Sequenced<String>>();
let mut enriched = clicks.with_latest_from(themes, |state| state.clone());

theme_tx.unbounded_send(Sequenced::with_timestamp("dark".to_string(), 1))?;
click_tx.unbounded_send(Sequenced::with_timestamp("save".to_string(), 2))?;

let state = unwrap_value(enriched.next().await);
assert_eq!(state.values(), vec!["save".to_string(), "dark".to_string()]);
# Ok(())
# }
```

Let values through only while another stream allows it, through `emit_when`:

```rust
use fluxion_rx::stream::emit_when::emit_when_ext::EmitWhenExt;
use fluxion_test_utils::helpers::{test_channel, unwrap_value};
use fluxion_test_utils::sequenced::Sequenced;
use futures::StreamExt;

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> anyhow::Result<()> {
let (event_tx, events) = test_channel::<Sequenced<i32>>();
let (enabled_tx, enabled) = test_channel::<Sequenced<i32>>();
let mut notifications = events.emit_when(enabled, |state| state.values()[1] > 0);

enabled_tx.unbounded_send(Sequenced::with_timestamp(1, 1))?;
event_tx.unbounded_send(Sequenced::with_timestamp(999, 2))?;

assert_eq!(*unwrap_value(notifications.next().await).value(), 999);
# Ok(())
# }
```

Compare each value with the one before it, through `combine_with_previous`:

```rust
use fluxion_rx::stream::combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt;
use fluxion_test_utils::helpers::{test_channel, unwrap_value};
use fluxion_test_utils::sequenced::Sequenced;
use futures::StreamExt;

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> anyhow::Result<()> {
let (tx, readings) = test_channel::<Sequenced<i32>>();
let mut paired = readings.combine_with_previous();

tx.unbounded_send(Sequenced::with_timestamp(1, 1))?;
tx.unbounded_send(Sequenced::with_timestamp(1, 2))?;
tx.unbounded_send(Sequenced::with_timestamp(2, 3))?;

let first = unwrap_value(paired.next().await);
assert!(first.previous().is_none());

let unchanged = unwrap_value(paired.next().await);
assert_eq!(unchanged.previous().map(|p| *p.value()), Some(*unchanged.current().value()));

let changed = unwrap_value(paired.next().await);
assert_ne!(changed.previous().map(|p| *p.value()), Some(*changed.current().value()));
# Ok(())
# }
```

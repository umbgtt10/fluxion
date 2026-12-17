# Composing operators

Every operator takes a stream of `StreamItem`s and returns one, so operators chain in any order. The order matters:
`combine_with_previous().filter_ordered(..)` pairs every value and then drops pairs, while
`filter_ordered(..).combine_with_previous()` pairs only the values kept. Each operator changes the item type, and
the next operator works on the new one. Each operator's own reference is its rustdoc; these chains are checked as
doc tests.

## Transform, then filter

`filter_ordered` sees each value; `map_ordered` builds a new item from each, and keeps its timestamp only if the
closure does:

```rust
use fluxion_rx::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_test_utils::helpers::{test_channel, unwrap_value};
use fluxion_test_utils::sequenced::Sequenced;
use futures::StreamExt;

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> anyhow::Result<()> {
let (tx, numbers) = test_channel::<Sequenced<i32>>();
let mut labels = numbers
    .filter_ordered(|n: &i32| *n > 0)
    .map_ordered(|item: Sequenced<i32>| {
        Sequenced::with_timestamp(format!("value {}", item.value()), item.timestamp())
    });

tx.unbounded_send(Sequenced::with_timestamp(-1, 1))?;
tx.unbounded_send(Sequenced::with_timestamp(5, 2))?;

let label = unwrap_value(labels.next().await);
assert_eq!(label.value(), "value 5");
assert_eq!(label.timestamp(), 2);
# Ok(())
# }
```

## Sample, then compare

`take_latest_when` samples a stream each time a trigger fires; `combine_with_previous` pairs each sample with the one
before it:

```rust
use fluxion_rx::stream::take_latest_when::take_latest_when_ext::TakeLatestWhenExt;
use fluxion_rx::stream::combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt;
use fluxion_test_utils::helpers::{test_channel, unwrap_value};
use fluxion_test_utils::sequenced::Sequenced;
use futures::StreamExt;

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> anyhow::Result<()> {
let (source_tx, source) = test_channel::<Sequenced<i32>>();
let (trigger_tx, trigger) = test_channel::<Sequenced<i32>>();
let mut samples = source.take_latest_when(trigger, |_| true).combine_with_previous();

source_tx.unbounded_send(Sequenced::with_timestamp(42, 1))?;
trigger_tx.unbounded_send(Sequenced::with_timestamp(0, 2))?;
let first = unwrap_value(samples.next().await);
assert!(first.previous().is_none());
assert_eq!(*first.current().value(), 42);
# Ok(())
# }
```

A sample is taken only when the trigger fires, so a new source value waits for the next trigger:

```rust
use fluxion_rx::stream::take_latest_when::take_latest_when_ext::TakeLatestWhenExt;
use fluxion_rx::stream::combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt;
use fluxion_test_utils::helpers::{test_channel, unwrap_value};
use fluxion_test_utils::sequenced::Sequenced;
use futures::StreamExt;

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> anyhow::Result<()> {
let (source_tx, source) = test_channel::<Sequenced<i32>>();
let (trigger_tx, trigger) = test_channel::<Sequenced<i32>>();
let mut samples = source.take_latest_when(trigger, |_| true).combine_with_previous();

source_tx.unbounded_send(Sequenced::with_timestamp(42, 1))?;
trigger_tx.unbounded_send(Sequenced::with_timestamp(0, 2))?;
unwrap_value(samples.next().await);

source_tx.unbounded_send(Sequenced::with_timestamp(99, 3))?;
trigger_tx.unbounded_send(Sequenced::with_timestamp(0, 4))?;
let second = unwrap_value(samples.next().await);
assert_eq!(second.previous().map(|p| *p.value()), Some(42));
assert_eq!(*second.current().value(), 99);
# Ok(())
# }
```

## Merge, then compare

`ordered_merge` makes one stream of several; what follows sees its items one at a time, in the merge's order:

```rust
use fluxion_rx::stream::ordered_merge::ordered_stream_ext::OrderedStreamExt;
use fluxion_rx::stream::combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt;
use fluxion_test_utils::helpers::{test_channel, unwrap_value};
use fluxion_test_utils::sequenced::Sequenced;
use futures::StreamExt;

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> anyhow::Result<()> {
let (left_tx, left) = test_channel::<Sequenced<i32>>();
let (right_tx, right) = test_channel::<Sequenced<i32>>();
let mut pairs = left.ordered_merge(vec![right]).combine_with_previous();

left_tx.unbounded_send(Sequenced::with_timestamp(1, 1))?;
let first = unwrap_value(pairs.next().await);
assert!(first.previous().is_none());
assert_eq!(*first.current().value(), 1);

right_tx.unbounded_send(Sequenced::with_timestamp(2, 2))?;
let second = unwrap_value(pairs.next().await);
assert_eq!(second.previous().map(|p| *p.value()), Some(1));
assert_eq!(*second.current().value(), 2);
# Ok(())
# }
```

## Combine, then compare

`combine_latest` emits a `CombinedState` of every stream's latest value; `combine_with_previous` pairs each state with
the one before it:

```rust
use fluxion_rx::stream::combine_latest::combine_latest_ext::CombineLatestExt;
use fluxion_rx::stream::combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt;
use fluxion_test_utils::helpers::{test_channel, unwrap_value};
use fluxion_test_utils::sequenced::Sequenced;
use futures::StreamExt;

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> anyhow::Result<()> {
let (left_tx, left) = test_channel::<Sequenced<i32>>();
let (right_tx, right) = test_channel::<Sequenced<i32>>();
let mut states = left.combine_latest(vec![right], |_| true).combine_with_previous();

left_tx.unbounded_send(Sequenced::with_timestamp(1, 1))?;
right_tx.unbounded_send(Sequenced::with_timestamp(2, 2))?;
let first = unwrap_value(states.next().await);
assert!(first.previous().is_none());
assert_eq!(first.current().values(), vec![1, 2]);
# Ok(())
# }
```

Each new value makes a new state, paired with the last:

```rust
use fluxion_rx::stream::combine_latest::combine_latest_ext::CombineLatestExt;
use fluxion_rx::stream::combine_with_previous::combine_with_previous_ext::CombineWithPreviousExt;
use fluxion_test_utils::helpers::{test_channel, unwrap_value};
use fluxion_test_utils::sequenced::Sequenced;
use futures::StreamExt;

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> anyhow::Result<()> {
let (left_tx, left) = test_channel::<Sequenced<i32>>();
let (right_tx, right) = test_channel::<Sequenced<i32>>();
let mut states = left.combine_latest(vec![right], |_| true).combine_with_previous();

left_tx.unbounded_send(Sequenced::with_timestamp(1, 1))?;
right_tx.unbounded_send(Sequenced::with_timestamp(2, 2))?;
unwrap_value(states.next().await);

left_tx.unbounded_send(Sequenced::with_timestamp(3, 3))?;
let second = unwrap_value(states.next().await);
assert_eq!(second.previous().map(|p| p.values()), Some(vec![1, 2]));
assert_eq!(second.current().values(), vec![3, 2]);
# Ok(())
# }
```

## Gate a combination

`take_while_with` lets a stream through while another stream's latest value passes a predicate. Here it gates
combined states:

```rust
use fluxion_rx::stream::combine_latest::combine_latest_ext::CombineLatestExt;
use fluxion_rx::stream::take_while_with::take_while_ext::TakeWhileExt;
use fluxion_test_utils::helpers::{test_channel, unwrap_value};
use fluxion_test_utils::sequenced::Sequenced;
use futures::StreamExt;

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> anyhow::Result<()> {
let (left_tx, left) = test_channel::<Sequenced<i32>>();
let (right_tx, right) = test_channel::<Sequenced<i32>>();
let (open_tx, open) = test_channel::<Sequenced<bool>>();
let mut gated = left
    .combine_latest(vec![right], |_| true)
    .take_while_with(open, |open| *open);

open_tx.unbounded_send(Sequenced::with_timestamp(true, 1))?;
left_tx.unbounded_send(Sequenced::with_timestamp(1, 2))?;
right_tx.unbounded_send(Sequenced::with_timestamp(2, 3))?;

assert_eq!(unwrap_value(gated.next().await).values(), vec![1, 2]);
# Ok(())
# }
```

and here a merge:

```rust
use fluxion_rx::stream::ordered_merge::ordered_stream_ext::OrderedStreamExt;
use fluxion_rx::stream::take_while_with::take_while_ext::TakeWhileExt;
use fluxion_test_utils::helpers::{test_channel, unwrap_value};
use fluxion_test_utils::sequenced::Sequenced;
use futures::StreamExt;

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> anyhow::Result<()> {
let (left_tx, left) = test_channel::<Sequenced<i32>>();
let (right_tx, right) = test_channel::<Sequenced<i32>>();
let (open_tx, open) = test_channel::<Sequenced<bool>>();
let mut gated = left.ordered_merge(vec![right]).take_while_with(open, |open| *open);

open_tx.unbounded_send(Sequenced::with_timestamp(true, 1))?;
left_tx.unbounded_send(Sequenced::with_timestamp(1, 2))?;
assert_eq!(*unwrap_value(gated.next().await).value(), 1);

right_tx.unbounded_send(Sequenced::with_timestamp(2, 3))?;
assert_eq!(*unwrap_value(gated.next().await).value(), 2);
# Ok(())
# }
```

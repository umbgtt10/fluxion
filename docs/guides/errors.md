# Errors

An error in fluxion is an item: it travels down the pipeline beside the values, and one bad item does not end the
pipeline. The decision is [ADR-0003](../ADRs/0003-errors-are-stream-items.md).

## Errors pass through

Every operator's item is `StreamItem<T>`: `Value(T)` or `Error(FluxionError)`. An operator works on the values and
passes each error on, in its place:

```rust
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_test_utils::helpers::test_channel_with_errors;
use fluxion_test_utils::sequenced::Sequenced;
use futures::StreamExt;

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> anyhow::Result<()> {
let (tx, source) = test_channel_with_errors::<Sequenced<i32>>();
let doubled = source.map_ordered(|item: Sequenced<i32>| {
    Sequenced::with_timestamp(item.value() * 2, item.timestamp())
});

tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(1, 1)))?;
tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("bad frame")))?;
tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(3, 3)))?;
drop(tx);

let items: Vec<_> = doubled.collect().await;
assert_eq!(items[0], StreamItem::Value(Sequenced::with_timestamp(2, 1)));
assert!(items[1].is_error());
assert_eq!(items[2], StreamItem::Value(Sequenced::with_timestamp(6, 3)));
# Ok(())
# }
```

`FluxionError` has two variants: `StreamProcessingError { context }`, built by `FluxionError::stream_error`, and
`TimeoutError { context }`, which `timeout` emits.

## Handling an error

`on_error` hands each error to a handler. An error the handler returns `true` for is consumed; one it returns
`false` for goes on down the pipeline:

```rust
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::stream::on_error::on_error_ext::OnErrorExt;
use fluxion_test_utils::helpers::test_channel_with_errors;
use fluxion_test_utils::sequenced::Sequenced;
use futures::StreamExt;

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> anyhow::Result<()> {
let (tx, source) = test_channel_with_errors::<Sequenced<i32>>();
let handled = source.on_error(|error| matches!(error, FluxionError::StreamProcessingError { .. }));

tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("bad frame")))?;
tx.unbounded_send(StreamItem::Error(FluxionError::timeout_error("no reply")))?;
tx.unbounded_send(StreamItem::Value(Sequenced::with_timestamp(7, 3)))?;
drop(tx);

let items: Vec<_> = handled.collect().await;
assert_eq!(items.len(), 2);
assert!(matches!(&items[0], StreamItem::Error(FluxionError::TimeoutError { .. })));
assert_eq!(items[1], StreamItem::Value(Sequenced::with_timestamp(7, 3)));
# Ok(())
# }
```

## Where an error ends a stream

A few operators end at an error, each saying so in its rustdoc under `# Errors`:

- `share` ends every subscriber's stream at the first error;
- `partition` sends the first error to both of its streams, then ends both;
- `timeout` emits its own `TimeoutError`, then ends;
- a subject's `error()` sends the error to every subscriber, then closes.

Others treat an error as an item: `take_items` and `skip_items` count it, and `window_by_count` drops the window it
interrupts.

## At the end of a pipeline

`subscribe` hands every item to its handler, an error too. An error the handler returns goes to the error callback,
and the subscription goes on:

```rust
use fluxion_core::cancellation_token::CancellationToken;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::stream_item::StreamItem;
use fluxion_rx::exec::subscribe::subscribe_ext::SubscribeExt;
use fluxion_test_utils::sequenced::Sequenced;
use futures::stream::iter;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> anyhow::Result<()> {
let items = iter(vec![
    StreamItem::Value(Sequenced::with_timestamp(1, 1)),
    StreamItem::Error(FluxionError::stream_error("bad frame")),
    StreamItem::Value(Sequenced::with_timestamp(3, 3)),
]);
let values = Arc::new(AtomicUsize::new(0));
let errors = Arc::new(AtomicUsize::new(0));
let (seen, failed) = (values.clone(), errors.clone());

items
    .subscribe(
        move |item: StreamItem<Sequenced<i32>>, _token: CancellationToken| {
            let seen = seen.clone();
            async move {
                match item {
                    StreamItem::Value(_) => {
                        seen.fetch_add(1, Ordering::SeqCst);
                        Ok(())
                    }
                    StreamItem::Error(error) => Err(error),
                }
            }
        },
        move |_error: FluxionError| {
            failed.fetch_add(1, Ordering::SeqCst);
        },
        None,
    )
    .await?;

assert_eq!(values.load(Ordering::SeqCst), 2);
assert_eq!(errors.load(Ordering::SeqCst), 1);
# Ok(())
# }
```

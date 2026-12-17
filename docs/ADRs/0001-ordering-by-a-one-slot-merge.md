# ADR-0001: Ordering by a one-slot merge

- Status: Accepted
- Decided: 0.1.0, recorded 2026-12-16

## Context

An operator that combines streams decides the order in which their items leave it. Items carry their timestamps
(ADR-0002). A 2025 draft of this record described a merge that held items back until no earlier item could arrive --
a watermark -- with errors bypassing that buffer. No version of fluxion built it: 0.8.0's merge and 0.9.0's both hold
one item per stream and wait for nothing.

## Decision

Every operator that merges streams merges them through `IndexedOrderedMerge`:

- it holds at most one item per input stream;
- each poll fills the empty slots of the streams that are ready, then yields the smallest item held, with the index of
  its stream;
- equal items come from the lower index first;
- it never waits for a stream that is pending, polls no stream again once it has ended, and ends when every stream
  has ended and nothing is held.

`StreamItem` orders an error before every value, so an error held beside values leaves first. `OrderedMerge` is the
same merge without the index. The users are `combine_latest`, `with_latest_from`, `emit_when`, `take_latest_when`,
`take_while_with`, `merge_with` and `ordered_merge`.

## Consequences

- Order holds among the items ready together, not globally: an item that arrives after a later-stamped one has left
  comes out after it.
- Within one stream, items keep their arrival order; no operator on a single stream reorders.
- "Smallest" is the items' `Ord`. fluxion's timestamped types -- `InstantTimestamped`, `CombinedState`, `WithPrevious`
  and fluxion-test-utils' `Sequenced` -- order by timestamp first, then by value, as their `==` compares; a user's type
  should order the same way.
- No latency is added waiting for a slow stream, and a silent stream stalls nothing. Memory is one item per stream.

## Alternatives

- **A watermark merge**: wait until every live stream holds an item, then emit the smallest. It orders globally
  among live streams, at the cost of latency set by the slowest stream and a stall while one stays silent. Not built;
  adopting it would be a new ADR superseding this one.
- **Errors buffered with values, errors ending the stream, timestamped errors** -- rejected in the 2025 draft: an
  error carries no timestamp (ADR-0003).

## Evidence

- `fluxion/src/ordered_merge/indexed_ordered_merge.rs`, `fluxion/src/ordered_merge/ordered_merge.rs`
- `fluxion-core/src/stream_item.rs` (`Ord`); the `Ord` of `fluxion/src/time/instant_timestamped.rs`,
  `fluxion/src/stream/combined_state.rs`, `fluxion/src/stream/with_previous.rs`, `fluxion-test-utils/src/sequenced.rs`
- the 2025 draft: `docs/history/ADR-001-draft-ordered-merge-temporal-ordering-semantics.md`

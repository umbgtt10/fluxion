# fluxion-merge, retired

fluxion-merge ended at 0.2.1. Its code is the `fluxion_rx::stream::merge_with` module of [fluxion-rx](https://crates.io/crates/fluxion-rx) from
0.9.0: `fluxion_merge::MergedStream` is `fluxion_rx::stream::merge_with::merged_stream::MergedStream`, and so on.

This release holds no code, and building it fails with a message pointing here. Depend on fluxion-rx instead:

```toml
[dependencies]
fluxion-rx = "0.9"
```

[Migrating from 0.8 to 0.9](https://github.com/umbgtt10/fluxion/blob/main/docs/guides/migrating-to-0.9.md) lists every change. fluxion-merge 0.2.1 stays on crates.io, and keeps
working.

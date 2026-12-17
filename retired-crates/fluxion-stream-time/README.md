# fluxion-stream-time, retired

fluxion-stream-time ended at 0.8.0. Its code is the `fluxion_rx::time` module of [fluxion-rx](https://crates.io/crates/fluxion-rx) from
0.9.0: `fluxion_stream_time::DebounceExt` is `fluxion_rx::time::debounce::debounce_ext::DebounceExt`, and so on.

This release holds no code, and building it fails with a message pointing here. Depend on fluxion-rx instead:

```toml
[dependencies]
fluxion-rx = "0.9"
```

[Migrating from 0.8 to 0.9](https://github.com/umbgtt10/fluxion/blob/main/docs/guides/migrating-to-0.9.md) lists every change. fluxion-stream-time 0.8.0 stays on crates.io, and keeps
working.

# fluxion-error, retired

fluxion-error ended at 0.1.1. Its code is the `fluxion_core::fluxion_error` module of [fluxion-core](https://crates.io/crates/fluxion-core) from
0.9.0: `fluxion_error::FluxionError` is `fluxion_core::fluxion_error::FluxionError`, and so on.

This release holds no code, and building it fails with a message pointing here. Depend on fluxion-core instead:

```toml
[dependencies]
fluxion-core = "0.9"
```

[Migrating from 0.8 to 0.9](https://github.com/umbgtt10/fluxion/blob/main/docs/guides/migrating-to-0.9.md) lists every change. fluxion-error 0.1.1 stays on crates.io, and keeps
working.

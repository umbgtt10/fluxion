# Contributing to Fluxion

Thank you for helping. Please read the [Code of Conduct](CODE_OF_CONDUCT.md) first.

## Setting up

The toolchain is the one `rust-toolchain.toml` pins; rustup installs it, with the embedded and WASM targets, on the
first build. The gates need these tools:

```bash
cargo install just cargo-nextest wasm-pack cargo-llvm-cov
cargo install cargo-stern4rust cargo-grout4rust cargo-shuck4rust cargo-dry4rust cargo-crap4rust cargo-twin4rust cargo-iceberg4rust
cargo install --locked cargo-shear
cargo install --locked cargo-deny --version 0.20.2
```

The Embassy tests need the nightly the justfile names
(`rustup toolchain install "$(just --evaluate nightly)" --profile minimal`). The WASM tests need Node.js, and
the embassy-sensors example needs QEMU's `qemu-system-arm`.

## The gates

A change is done when both gates are green. CI runs the same commands, on Linux, Windows and macOS (ADR-0013).

```bash
just stage1   # every build and every test, under every runtime; formats in place when run locally
just stage2   # every example run, then the house tools against their baselines
just stage3   # the benchmarks, on demand
```

A baseline only shrinks: stage 2 fails on a finding a change adds, never on one already recorded.

## The rules, in short

`CLAUDE.md` holds them in full; the house tools enforce most of them.

- **Imports** name the file that defines the item: no prelude, no re-exports, no fully qualified paths in code
  (ADR-0011).
- **One type per file**; `pub mod` only in `mod.rs` and `lib.rs`.
- **No `unsafe`**, no `.unwrap()` or `.expect()` in library code, no `Result` items: errors travel as
  `StreamItem::Error` (ADR-0003).
- **Tests** are integration tests only, one test file per source file at the mirrored path, named
  `<source file>_tests.rs`, in Arrange / Act / Assert, named `<method>_<description>_<outcome>`, and they never sleep
  or read a clock (ADR-0012).
- **Docs**: each operator's rustdoc is its reference, with its behaviour, errors, emitted timestamp, runtimes and a
  runnable example; every Rust block in the README and the guides is a doc test (ADR-0016).

## Adding an operator

See the criteria in the [ROADMAP](docs/ROADMAP.md#adding-an-operator), and open an issue with the proposed semantics
before the code.

1. A folder `fluxion/src/stream/<operator>/` (or `time/`, `exec/`) with `mod.rs` and `<operator>_ext.rs`, the
   extension trait, registered in the parent `mod.rs` behind the runtimes it supports.
2. Its tests in `fluxion/tests/stream/<operator>/<operator>_ext_tests.rs`, registered in the parent `mod.rs`.
3. Its rustdoc on the trait method, as above.
4. A benchmark in `fluxion/benches/` when its cost matters.
5. A line in the README's operator index and in the CHANGELOG.

## Pull requests

Branch from `main`, keep a change to one subject, and describe what changed and why.

## License

By contributing you agree that your contributions are licensed under the Apache License, Version 2.0.

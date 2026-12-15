# Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
# Licensed under the Apache License, Version 2.0
# http://www.apache.org/licenses/LICENSE-2.0
# SPDX-License-Identifier: Apache-2.0

# just looks for a POSIX `sh` on Windows and there is not reliably one on PATH;
# PowerShell is the one shell guaranteed present there. Only recipe bodies are
# shell-interpreted, so this affects Windows alone.
set windows-shell := ["powershell.exe", "-NoLogo", "-NoProfile", "-Command"]

# Set by just itself rather than per line, so it reaches whichever shell runs
# the body.
export RUSTFLAGS := "-D warnings"
export RUSTDOCFLAGS := "-D warnings"

# CI fails on drift instead of rewriting files nobody is there to review; a
# local run still formats in place.
fmt_mode := if env('CI', '') != '' { '--check' } else { '' }

# The runtimes that run on a host: every test that needs a std runtime runs
# under all four at once, as the CI this replaces did.
std_runtimes := "runtime-tokio,runtime-async-std,runtime-smol,runtime-wasm"

default:
    @just --list

# Every test and every build check: docs/PLAN-0.9.0.md lists each check the
# PowerShell scripts and the CI workflow ran and where it went.
stage1: format consistency builds lints tests runtimes wasm examples

# Formatting, the workspace's and the WASM dashboard's.
format:
    cargo fmt --all {{fmt_mode}}
    cargo fmt --manifest-path examples/wasm-dashboard/Cargo.toml {{fmt_mode}}

# The README's examples as tested, and each runtime exposing its operators and
# only those.
consistency:
    cargo xtask readme --check
    cargo xtask feature-gating

# no_std with alloc alone, the embedded target, every feature together, the
# release build, the benchmarks and the docs.
builds:
    cargo check --no-default-features --features alloc --workspace --exclude xtask
    cargo build --no-default-features --features alloc --workspace --exclude xtask
    cargo build --target thumbv7em-none-eabihf --no-default-features --features alloc -p fluxion-core
    cargo check --all-features --lib --bins --examples --workspace
    cargo build --release --all-features --lib --bins --examples --workspace
    cargo bench --no-run --all-features --workspace
    cargo doc --no-deps --all-features --workspace

lints:
    cargo clippy --all-targets --workspace --features "{{std_runtimes}}" -- -D warnings
    cargo clippy --package fluxion-runtime --all-targets --features "{{std_runtimes}}" -- -D warnings
    cargo clippy --all-features --lib --bins --examples --workspace -- -D warnings

# The tests under the four host runtimes at once, and the doc tests.
tests:
    cargo nextest run --workspace --lib --bins --tests --examples --features "{{std_runtimes}}"
    cargo test --doc --workspace --features "{{std_runtimes}}"

# Each crate under one runtime alone: smol, then async-std, then Embassy on
# nightly, one thread at a time.
runtimes:
    cargo test --package fluxion-core --features runtime-smol --no-default-features --test all_tests
    cargo test --package fluxion-stream-time --features runtime-smol --no-default-features --test all_tests
    cargo test --package fluxion-stream --features runtime-smol --no-default-features --test all_tests
    cargo test --package fluxion-exec --features runtime-smol --no-default-features
    cargo test --package fluxion-core --features runtime-async-std --no-default-features --test all_tests
    cargo test --package fluxion-stream-time --features runtime-async-std --no-default-features --test all_tests
    cargo test --package fluxion-stream --features runtime-async-std --no-default-features --test all_tests
    cargo test --package fluxion-exec --features runtime-async-std --no-default-features
    cargo +nightly test --package fluxion-core --features runtime-embassy --test all_tests -- --test-threads=1
    cargo +nightly test --package fluxion-stream --features runtime-embassy --test all_tests -- --test-threads=1
    cargo +nightly test --package fluxion-stream-time --features runtime-embassy --no-default-features --test all_tests -- --test-threads=1
    cargo +nightly build --package fluxion-runtime --no-default-features --features runtime-embassy

# fluxion-core and fluxion-stream-time compiled to WASM, tested under Node.js.
wasm:
    cargo xtask wasm

examples: stream-aggregation legacy-integration embassy-sensors

[working-directory: 'examples/stream-aggregation']
stream-aggregation:
    cargo run --release

[working-directory: 'examples/legacy-integration']
legacy-integration:
    cargo run --release

# Built for the Cortex-M4F; run for its 30-second demo under QEMU where QEMU is
# installed, as the script this replaces did.
[unix]
[working-directory: 'examples/embassy-sensors']
embassy-sensors:
    cargo build --release --target thumbv7em-none-eabihf
    if command -v qemu-system-arm >/dev/null; then timeout 35 qemu-system-arm -cpu cortex-m4 -machine mps2-an386 -nographic -semihosting-config enable=on,target=native -kernel target/thumbv7em-none-eabihf/release/embassy-sensors || test $? -eq 124; else echo "qemu-system-arm not found: embassy-sensors built, not run"; fi

[windows]
[working-directory: 'examples/embassy-sensors']
embassy-sensors:
    cargo build --release --target thumbv7em-none-eabihf

# The house tools against their baselines: shape and style, design, tests,
# duplication, CRAP, mirrored tests, file risk, unused dependencies and the
# supply chain.
stage2:
    cargo xtask stage2

# The README's examples rewritten from the files they are tested in.
readme:
    cargo xtask readme

# On demand only: nothing commits benchmark results back.
bench:
    cargo bench -p fluxion-core -p fluxion-stream -p fluxion-stream-time -p fluxion-ordered-merge

# On demand: an HTML coverage report.
coverage:
    cargo llvm-cov --workspace --exclude xtask --exclude fluxion-test-utils --features "{{std_runtimes}}" --html

# ripe4rust's plan: which upgrades are ripe, which to ask, which wait.
ripe:
    cargo ripe4rust plan

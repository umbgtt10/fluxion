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

# The nightly the Embassy tests run on, named here alone: CI installs
# `just --evaluate nightly`. Moving it is a commit of its own, as for the
# stable toolchain in rust-toolchain.toml.
nightly := "nightly-2026-12-17"

default:
    @just --list

# Every test and every build check: docs/history/PLAN-0.9.0.md lists each check the
# PowerShell scripts and the CI workflow ran and where it went.
stage1: format consistency builds lints tests runtimes wasm

# Formatting, the workspace's and the WASM dashboard's.
format:
    cargo fmt --all {{fmt_mode}}
    cargo fmt --manifest-path examples/wasm-dashboard/Cargo.toml {{fmt_mode}}
    cargo fmt --manifest-path examples/embassy-sensors/Cargo.toml {{fmt_mode}}
    cargo fmt --manifest-path examples/legacy-integration/Cargo.toml {{fmt_mode}}

# Each runtime exposing its operators and only those.
consistency:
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
    cargo clippy --package fluxion-rx --all-targets --features "{{std_runtimes}}" -- -D warnings
    cargo clippy --all-features --lib --bins --examples --workspace -- -D warnings

# The tests under the four host runtimes at once, and the doc tests; then
# fluxion-core's without `multi-threaded`, as Embassy and WASM build it.
tests:
    cargo nextest run --workspace --lib --bins --tests --examples --features "{{std_runtimes}}"
    cargo test --doc --workspace --features "{{std_runtimes}}"
    cargo nextest run --package fluxion-core --no-default-features --features std --tests

# fluxion-rx under one runtime alone: smol, then async-std, each spawning on its
# own executor, then Embassy on nightly, one thread at a time -- with the
# default features beside it, as the operators' tests ran, and alone, as the
# time operators' did. fluxion-core names no runtime: its tests run in `tests`.
# The README's examples, fluxion-rx's `readme` doc tests, run beside the first
# three, as they did while they were tests.
runtimes:
    cargo test --package fluxion-rx --features runtime-smol --no-default-features --test all_tests
    cargo test --package fluxion-rx --features runtime-smol --no-default-features --doc readme
    cargo test --package fluxion-rx --features runtime-async-std --no-default-features --test all_tests
    cargo test --package fluxion-rx --features runtime-async-std --no-default-features --doc readme
    cargo +{{nightly}} test --package fluxion-rx --features runtime-embassy --test all_tests -- --test-threads=1
    cargo +{{nightly}} test --package fluxion-rx --features runtime-embassy --doc readme
    cargo +{{nightly}} test --package fluxion-rx --features runtime-embassy --no-default-features --test all_tests -- --test-threads=1
    cargo +{{nightly}} build --package fluxion-rx --no-default-features --features runtime-embassy

# fluxion-rx compiled to WASM, tested under Node.js.
wasm:
    cargo xtask wasm

# Every example run, then the house tools against their baselines: shape and
# style, design, tests, duplication, CRAP, mirrored tests, file risk, unused
# dependencies and the supply chain.
stage2:
    cargo xtask stage2

# The examples alone: stream-aggregation and legacy-integration on the host,
# embassy-sensors on the Cortex-M4F under QEMU, the WASM dashboard built.
examples:
    cargo xtask examples

# The benchmarks, on demand only: nothing commits their results back.
stage3:
    cargo bench -p fluxion-core -p fluxion-rx

# On demand: an HTML coverage report.
coverage:
    cargo llvm-cov --workspace --exclude xtask --exclude fluxion-test-utils --features "{{std_runtimes}}" --html

# ripe4rust's plan: which upgrades are ripe, which to ask, which wait.
ripe:
    cargo ripe4rust plan

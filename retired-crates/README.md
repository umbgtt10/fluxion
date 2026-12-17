# The retired crates' last releases

fluxion ended seven crates: five in 0.9.0, merged into `fluxion-rx`, and two earlier, `fluxion-merge` (into
`fluxion-stream`, now `fluxion_rx::stream::merge_with`) and `fluxion-error` (into `fluxion-core`). Each folder here is
that crate's last release, 0.9.0: no code, a README and crate documentation saying where the code went, and a
`compile_error!` with the same message, so whoever moves to it learns where to go. The message is left out under
`cfg(doc)`, so docs.rs renders the page.

| crate | its last version with code | its code now |
|---|---|---|
| `fluxion-stream` | 0.8.0 | `fluxion_rx::stream` in `fluxion-rx` |
| `fluxion-stream-time` | 0.8.0 | `fluxion_rx::time` in `fluxion-rx` |
| `fluxion-exec` | 0.8.0 | `fluxion_rx::exec` in `fluxion-rx` |
| `fluxion-runtime` | 0.8.0 | `fluxion_rx::runtime` in `fluxion-rx` |
| `fluxion-ordered-merge` | 0.8.0 | `fluxion_rx::ordered_merge` in `fluxion-rx` |
| `fluxion-merge` | 0.2.1 | `fluxion_rx::stream::merge_with` in `fluxion-rx` |
| `fluxion-error` | 0.1.1 | `fluxion_core::fluxion_error` in `fluxion-core` |

Each is a package of its own, outside the workspace, so no gate builds it. Each is published once, at the 0.9.0
release, from its folder: `cargo publish --no-verify`, as the verification would build it and meet the error.
Before that, in each folder: `cargo doc` succeeds and `cargo check` fails with the message.

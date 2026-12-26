# Language Profile: Rust

Binds [`ARCHITECTURE.md`](../ARCHITECTURE.md) to Rust (`Cargo` workspaces, `#![no_std]` core, `clippy`). Exact workspace lints and `justfile` recipes live in `templates/rust/`.

- **Tier 0:** Single crate or `core` + `cli`/`bin` split with `clippy` and fast behavior tests.
- **Tier 1+:** Crates under `crates/` declaring workspace lints and `[package.metadata.arch]` roles.
- **Escalation tools (opt-in):** `cargo-machete`, `proptest`, `stateright`, `cargo-mutants`, paused-clock async simulation.

# Language Profile: Rust

Binds [`ARCHITECTURE.md`](../ARCHITECTURE.md) to Rust (`Cargo` workspaces, `#![no_std]` core, `clippy`). Exact workspace lints and `justfile` recipes live in `templates/rust/`.

- **Tier 0:** Single crate or `core` + `cli`/`bin` split with `clippy` and fast behavior tests.
- **Tier 1+:** Crates under `crates/` declaring workspace lints and `[package.metadata.arch]` roles.
- **Guardrails:** Pure `#![no_std]` core (`F1.1`), external domain tests under `tests/` with `/// covers: <ID>` (`F2.12`, `F7.5`), ambient authority confined via `foundations/ambient.toml` → `clippy.toml` (`F5.3`). Run `arch-check list --lang rust` for active checks.
- **Escalation tools (opt-in):** `cargo-machete`, `proptest`, `stateright`, `cargo-mutants`, paused-clock async simulation.

# Language Profile: Rust

Binds [`ARCHITECTURE.md`](../ARCHITECTURE.md) to Rust (`Cargo` workspaces, `#![no_std]` core, `clippy`). Exact workspace lints and `justfile` recipes live in `templates/rust/`.

- **Tier 0:** Single crate or `core` + `cli`/`bin` split with `clippy` and fast behavior tests.
- **Tier 1+:** Crates under `crates/` declaring workspace lints and `[package.metadata.arch]` roles.
- **Guardrails:** Pure `#![no_std]` core (`arch::impure_core`), external behavior tests under `tests/` with `/// covers: <ID>` (`arch::inline_core_tests`, `arch::test_reads_repo_files`), zero implementation comments (`arch::implementation_comment`), and ambient authority confined via `foundations/ambient.toml` → `clippy.toml` (`arch::ungranted_ambient_authority`). Run `arch-check list --lang rust` for active lints.
- **Escalation tools (opt-in):** `cargo-machete`, `proptest`, `stateright`, `cargo-mutants`, paused-clock async simulation.

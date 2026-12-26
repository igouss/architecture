# Language Profile: Rust

Binds [`ARCHITECTURE.md`](../ARCHITECTURE.md) to Rust (`Cargo` workspaces, `#![no_std]` core, `clippy`, `proptest`).

## Commands

- `just check` — `cargo clippy --workspace --all-targets -- -D warnings`, `wasm32v1-none` core build, `arch-check check .`
- `just check-list` — `arch-check list --lang rust` (prints exact rules and enforcement layers)
- `just gate` — `just check` + `cargo test --workspace` + `cargo deny check`
- `just ambient` — `arch-check ambient .` (regenerates `clippy.toml` ambient-authority disallow lists from `foundations/ambient.toml`)

## Layout & Manifests

- **Tier 0:** Single crate or `core` + `cli`/`bin` split with `cargo clippy -- -D warnings` and fast unit tests.
- **Tier 1+:** Crates under `crates/` declaring `[lints] workspace = true` and `[package.metadata.arch]`:

```toml
[package.metadata.arch]
role = "domain"                  # kit | kit-ports | kit-testing | test | api | domain | ports | app | adapter-driven | adapter-driving | entry | shell | checks
context = "cart"                 # optional at Tier 0; required per context at Tier 1+
# port = "cart::CartRepository"  # driven adapters
```

## Compiler & Lint Guardrails

- **Workspace lints:** Defined in `templates/rust/Cargo.toml`; reject unknown/stale boundary fields with `#[serde(deny_unknown_fields)]`.
- **Pure core (`domain`, `kit`, `api`):** `#![no_std]` (verified with `--target wasm32v1-none`), `deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing, clippy::arithmetic_side_effects, clippy::print_stdout, clippy::print_stderr, clippy::dbg_macro)`.
- **Domain tests:** External integration tests under `tests/` (not inline `#[cfg(test)]` in `src/`), annotated with `/// covers: <ID>`.
- **Ambient authority (F5.3):** Confined via `foundations/ambient.toml` → generated `clippy.toml` disallow lists.

## Escalation Tools (Add When Needed)

- Unused dependency detection: `cargo-machete`
- Property testing: `proptest`
- Model checking (Tier 2 sagas/coordinators): `stateright`
- Mutation testing: `cargo-mutants --in-diff`
- Deterministic async simulation: single-threaded `tokio` with paused clock (`tokio::time::pause()`)

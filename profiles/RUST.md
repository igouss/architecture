# Language Profile: Rust

Binds `ARCHITECTURE.md` and `FOUNDATIONS.md` (F1–F11) to Rust (`Cargo` workspaces, `no_std`, `tokio`, `WIT`, `syn`, `Stateright`, `cargo-mutants`). This profile preserves the full Dec 18, 2026 Rust standard.

## 1. Workspace Layout and Manifests

- **Unit root:** `crates/` (plus `guests/` as a separate Cargo workspace if components exist, and `tests/` for workspace-level contract, simulation, model, golden, and end-to-end test crates).
- **Role metadata:** Every crate declares `[package.metadata.arch]` in its `Cargo.toml`:

```toml
[lints]
workspace = true

[package.metadata.arch]
role = "domain"                  # kit | kit-ports | kit-testing | test | api | domain | ports | app | adapter-driven | adapter-driving | entry | shell | checks | guest
context = "cart"                 # api, domain, ports, app; entry lists contexts = ["cart", "billing"]
# port = "cart::CartRepository"  # driven adapters only; context is the port's prefix (or "kit::<Trait>")
# calls = "billing"              # context-<other> adapters only
# timeout_ms = 2000              # driven adapters leaving the process (F6.9)
# max_in_flight = 32
# breaker = { failures = 5, cooldown_ms = 30000 }
# max_request_bytes = 65536      # driving adapters (F6.10)
```

- **Workspace `Cargo.toml` lints** (apply to every crate):

```toml
[workspace.lints.rust]
unsafe_code = "forbid"

[workspace.lints.clippy]
wildcard_enum_match_arm = "deny"
match_wildcard_for_single_variants = "deny"
allow_attributes = "deny"
allow_attributes_without_reason = "deny"
```

- **Role lint sets** (`foundations/lints/<role>.txt`), placed at the top of each crate's `src/lib.rs`:
  - `domain.txt` and `kit.txt`:

```rust
#![deny(
    clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::panic_in_result_fn,
    clippy::indexing_slicing, clippy::arithmetic_side_effects,
    clippy::todo, clippy::unimplemented, clippy::unreachable,
    clippy::print_stdout, clippy::print_stderr, clippy::dbg_macro,
    clippy::struct_excessive_bools, clippy::fn_params_excessive_bools,
    clippy::cognitive_complexity, clippy::too_many_lines,
)]
```

  - `api.txt`: same as `domain.txt`, omitting `cognitive_complexity` and `too_many_lines`.
  - `ports.txt`, `app.txt`, `kit-ports.txt`: omit the two bool lints and the two complexity lints.
- **Per-crate `clippy.toml`:**
  - `domain` and `kit`: `max-struct-bools = 0`, `max-fn-params-bools = 0`, `cognitive-complexity-threshold = 10`, `too-many-lines-threshold = 40` (no `allow-*-in-tests` because F2.12 keeps tests in `tests/`).
  - `api`: adds `allow-{unwrap,expect,panic,indexing-slicing,print,dbg}-in-tests = true`, omits complexity thresholds.
  - `ports`, `app`, `kit-ports`: carries the six `allow-*-in-tests = true` keys only.
  - All scoped crates also merge generated `disallowed-methods` and `disallowed-types` from `foundations/ambient.toml` via `just ambient` (F5.3).

## 2. Building-Block Signatures

```rust
// Aggregate (and saga)
fn initial() -> State;
fn decide(state: &State, command: Command, env: &Envelope) -> Result<Outcome, Rejection>;
fn apply(state: State, fact: &Fact) -> Applied<State>;
fn evolve(state: State, fact: &Fact) -> State;           // provided by kit
pub enum Applied<S> { Applied(S), Impossible(S) }        // in kit
pub struct Outcome { pub facts: Vec<Fact>, pub requests: Vec<Request>, pub reply: Reply }

// Coordinator
fn keys(command: &Command) -> Keys;
fn decide(states: &Loaded, command: Command, env: &Envelope) -> Result<Coordinated, Rejection>;
pub struct Coordinated { pub facts: Vec<Tagged>, pub requests: Vec<Request>, pub reply: Reply }
```

- **Ports:** Rust `trait`s in `<ctx>-ports`, every method returning `Result<_, E>` (directly, from `async fn`, or `impl Future<Output = Result<_, E>> + Send`), with `E` an enum in the same ports crate.
- **DTO twins:** Stored state lives in `<ctx>-domain/src/dto/v<N>.rs` with `#[derive(Deserialize)]` and `TryFrom` into `State`. Value types implement `Deserialize` only via `#[serde(try_from = "...")]`.
- **Deprecations:** `#[deprecated(note = "remove after YYYY-MM-DD")]`. The single allowed suppression in domain/api `src/` is `#[expect(deprecated, reason = "F11.1: until YYYY-MM-DD")]`.
- **Traceability comments:** `/// covers: CELL-023, P7`.

## 3. Rule Enforcement Map (F1–F11)

| Rules | Concrete Rust Enforcement |
| --- | --- |
| **F1.1** | `#![no_std]` + no `extern crate std` + builds for `wasm32v1-none` (pinned in `rust-toolchain.toml`) |
| **F1.2** | `unsafe_code = "forbid"` (guests: `"deny"`) |
| **F1.3 / F1.6** | `cargo clippy --workspace --all-targets -- -D warnings` (and in `guests/`) |
| **F1.4** | Pure guests: `wasm32v1-none` + `wasm-tools component new`; other guests: `wasm32-wasip2` |
| **F1.5** | Custom check in `crates/checks`: `[lints] workspace = true` + `foundations/lints/<role>.txt` |
| **F2.1–F2.3** | Clippy (`wildcard_enum_match_arm`, `unwrap_used`, `expect_used`, `panic`, `indexing_slicing`, `arithmetic_side_effects`, `print_*`, `dbg_macro`) |
| **F2.4** | Clippy (`struct_excessive_bools`, `fn_params_excessive_bools` = 0) + `syn` check for `bool`/`Option<bool>` in enum variants & tuples |
| **F2.5–F2.14** | `syn` checks in `crates/checks`: workspace error enums only (no `anyhow`/`eyre`/`Box<dyn Error>`), no hash collections in `domain-deps.txt` (`BTreeMap`/`BTreeSet` only), no `pub` fields in `src/model/` or `kit::Value`, `Deserialize` re-parses, no `async`/`.await` in domain, `evolve`/`apply` never return `Result`/`Option`, Command/Fact/Rejection naming, no `#[cfg(test)]` in domain `src/`, named Api fields, bounded `kit` collections |
| **F2.15** | Clippy `cognitive_complexity <= 10`, `too_many_lines <= 40` in `domain` & `kit` |
| **F3.1–F3.4** | `syn` suppression check; `allow_attributes` + `allow_attributes_without_reason`; no `-A`/`-W`/`--cap-lints` in CI/justfile; CODEOWNERS on lint/mutants configs |
| **F4.1–F4.7** | `cargo metadata`, `cargo tree -e normal,no-proc-macro` ⊆ `foundations/domain-deps.txt`, `cargo deny check`, `foundations/confined.toml`, `port`/`calls`/`contexts` checks |
| **F5.1–F5.3** | `wasm-tools component wit` vs `foundations/imports/`; `just ambient` generates per-crate `clippy.toml` `disallowed-methods`/`disallowed-types` from `foundations/ambient.toml` |
| **F6.1–F6.10** | `syn` port checks; `wit-parser` version/result checks; `tests/contracts/` (with `memory-*` twins, paused-clock timeout/bulkhead/breaker tests, and `stats_alloc` heap-bound check for `max_request_bytes`); `foundations/contracts/` schema diff; `tests/golden/` |
| **F7.1–F7.6** | CODEOWNERS; `cargo public-api diff` on `foundations/protected-units.txt`; `cargo test --workspace -- --list` superset check; `tests/fixtures/foundations/`; `/// covers:`; ADR `## Trade-offs` check |
| **F8.1–F8.7** | `cargo test --workspace` + `proptest`; `cargo mutants --in-diff` per domain/api crate (`.cargo/mutants.toml`); `tests/sim-<ctx>/` deterministic replay & fault injection (`tokio` single-threaded + paused clock); `foundations/bench-budgets.toml`; `tests/stories/main.rs`; `tests/models/` Stateright models |
| **F9–F11** | `spec-lint` in `crates/checks`; `just demo-s<N> check`; `git log -S` deprecation sunset with `CHECKS_TODAY`; `cargo update --dry-run --verbose`; `foundations/slo.toml` + `breaches.toml` |

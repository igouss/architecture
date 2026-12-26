# Foundations Rule Mapping to `arch-check`

[`igouss/arch-check`](https://github.com/igouss/arch-check) is a standalone, project-agnostic linter with Clippy-style lint names (`arch::<lint>`), groups, and `deny` / `warn` / `allow` levels so it can be used in any repository without carrying this standard's `F#.#` numbering.

This document maps this standard's Foundations rule IDs onto the lints implemented in `arch-check` (run `arch-check list` or `arch-check explain <lint>` for live enforcement layers and fix guidance).

## Source-Code Lints Implemented in `arch-check`

| Foundations ID | `arch-check` Lint | Group | What It Enforces |
| :--- | :--- | :--- | :--- |
| **`F1.1`** | `arch::impure_core` | `purity` | Pure hostless `domain`/`api`/`kit` core (`#![no_std]`, no host imports/globals, Blood `caps: []`) |
| **`F1.2`** | `arch::unsafe_escape` | `safety` | No `unsafe`, TypeScript `any`, or FFI/extern outside exempted non-core adapters (`ffi_adr`) |
| **`F1.5`** | `arch::missing_unit_metadata` | `structure` | Explicit unit `role` metadata and required language lint/toolchain config |
| **`F2.3`** | `arch::console_output_in_core` | `purity` | No `stdout`/`stderr`/`console` output in `domain`/`api`/`kit`/`ports`/`app` |
| **`F2.9`** | `arch::async_in_domain` | `purity` | Synchronous `domain` (no `async`/`await`/`Promise`/`spawn`) |
| **`F2.12`** | `arch::inline_core_tests` | `structure` | `domain`/`kit` tests live in external `tests/`, not inside `src/` |
| **`F3.1`** | `arch::silent_lint_suppression` | `hygiene` | No silent lint/type suppressions in pure core `src/` |
| **`F3.2`** | `arch::compat_shim` | `hygiene` | No deprecation or backward-compatibility shims (`#[deprecated]`, `@deprecated`, `TODO(compat)`) |
| **`F3.3`** | `arch::excessive_public_api` | `boundaries` | Public API exports stay within `max_pub_items` budget |
| **`F4.1`** | `arch::forbidden_workspace_dep` | `dependencies` | Workspace dependencies obey the role matrix and cross-context isolation |
| **`F4.2`** | `arch::unlisted_domain_dep` | `dependencies` | External `domain`/`api`/`kit` deps are allow-listed in `foundations/domain-deps.txt` |
| **`F4.3`** | `arch::cyclic_dependency` | `dependencies` | Workspace and Tier-0 dependency graph is strictly acyclic |
| **`F4.4`** | `arch::test_dep_in_prod` | `dependencies` | Testing units (`kit-testing`, `test`) stay in dev-dependencies |
| **`F4.5`** | `arch::leaked_confined_dep` | `dependencies` | Vendor deps in `foundations/confined.toml` stay inside their designated adapter |
| **`F4.6`** | `arch::missing_adapter_metadata` | `boundaries` | Driven adapters declare `port` (and `calls` for cross-context app deps) |
| **`F4.7`** | `arch::cross_quantum_sync_call` | `boundaries` | Synchronous cross-context calls stay inside one entry quantum's `contexts` |
| **`F5.3`** | `arch::ungranted_ambient_authority` | `authority` | Ambient host authority is granted in `foundations/ambient.toml` and synced to `clippy.toml`/Blood `caps` |
| **`F7.4`** | `arch::missing_negative_fixture` | `hygiene` | Negative fixtures prove each lint catches its expected violation (`arch-check fixtures`) |

## Rules Enforced Outside `arch-check`

- **Native compilers & linters (`F1.3`, `F2.1`, `F2.2`):** Zero compiler/linter warnings, exhaustive sum-type matches, and no panics/unchecked indexing in core are enforced by `rustc`/`clippy`, `tsc`/`biome`, and `blood check`/`blood lint`.
- **Documentation & spec governance (`F7.5`–`F7.8`):** `arch-check` operates exclusively on source code and manifests. Repos that enforce ADR/spec/link hygiene do so with dedicated repo-local doc scripts (e.g., `pi-roam-workspace/scripts/check-docs.mjs`).

## Per-Project Level Overrides

All `arch-check` lints default to `deny`. Projects adopting `arch-check` incrementally can override individual lints or groups (`all`, `purity`, `safety`, `structure`, `hygiene`, `boundaries`, `dependencies`, `authority`) in `foundations/arch.toml` (`[lints]`) or on the command line via `-D` / `-W` / `-A` (including `-D warnings`).

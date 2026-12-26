# Rule Enforcement Catalog (`arch-check` vs. Compilers vs. Repo Scripts)

This standard uses self-describing, order-free rule handles rather than numbered `F#.#` IDs:

- **`arch::<lint>`** — cross-language source-code and manifest lints enforced by [`igouss/arch-check`](https://github.com/igouss/arch-check) (run `arch-check list` or `arch-check explain <lint>` for live enforcement layers and fix guidance).
- **`compiler::<rule>`** — type- and compiler-level invariants enforced natively by each language's toolchain.
- **Repo-local doc checks** — optional ADR/spec/link scripts kept inside documentation-heavy repos (e.g. `pi-roam-workspace/scripts/check-docs.mjs`), separate from `arch-check`.

## Source-Code Lints Implemented in `arch-check`

| Group | Lint | What It Enforces |
| :--- | :--- | :--- |
| `arch::purity` | `arch::impure_core` | Pure hostless `domain`/`api`/`kit` core (`#![no_std]`, no host imports/globals, Blood `caps: []`) |
| `arch::purity` | `arch::console_output_in_core` | No `stdout`/`stderr`/`console` output in `domain`/`api`/`kit`/`ports`/`app` |
| `arch::purity` | `arch::async_in_domain` | Synchronous `domain` (no `async`/`await`/`Promise`/`spawn`) |
| `arch::safety` | `arch::unsafe_escape` | No `unsafe`, TypeScript `any`, or FFI/extern outside exempted non-core adapters (`ffi_adr`) |
| `arch::structure` | `arch::missing_unit_metadata` | Explicit unit `role` metadata and required language lint/toolchain config |
| `arch::structure` | `arch::inline_core_tests` | `domain`/`kit` tests live in external `tests/`, not inside `src/` |
| `arch::structure` | `arch::test_reads_repo_files` | Tests never read committed repo files outside `fixtures/` and temp dirs |
| `arch::hygiene` | `arch::silent_lint_suppression` | No silent lint/type suppressions in pure core `src/` |
| `arch::hygiene` | `arch::compat_shim` | No deprecation or backward-compatibility shims (`#[deprecated]`, `@deprecated`, `TODO(compat)`) |
| `arch::hygiene` | `arch::implementation_comment` | No implementation comments (`//`, `/* */`) in `src/` or `tests/`; keep doc comments (`///`, `//!`, `/** */`) and `covers:` annotations |
| `arch::hygiene` | `arch::missing_negative_fixture` | Negative fixtures prove each lint catches its expected violation (`arch-check fixtures`) |
| `arch::boundaries` | `arch::excessive_public_api` | Public API exports stay within `max_pub_items` budget |
| `arch::boundaries` | `arch::missing_adapter_metadata` | Driven adapters declare `port` (and `calls` for cross-context app deps) |
| `arch::boundaries` | `arch::cross_quantum_sync_call` | Synchronous cross-context calls stay inside one entry quantum's `contexts` |
| `arch::dependencies` | `arch::forbidden_workspace_dep` | Workspace dependencies obey the role matrix and cross-context isolation |
| `arch::dependencies` | `arch::unlisted_domain_dep` | External `domain`/`api`/`kit` deps are allow-listed in `foundations/domain-deps.txt` |
| `arch::dependencies` | `arch::cyclic_dependency` | Workspace and Tier-0 dependency graph is strictly acyclic |
| `arch::dependencies` | `arch::test_dep_in_prod` | Testing units (`kit-testing`, `test`) stay in dev-dependencies |
| `arch::dependencies` | `arch::leaked_confined_dep` | Vendor deps in `foundations/confined.toml` stay inside their designated adapter |
| `arch::authority` | `arch::ungranted_ambient_authority` | Ambient host authority is granted in `foundations/ambient.toml` and synced to `clippy.toml`/Blood `caps` |

## Native Compiler Invariants (Outside `arch-check`)

- `compiler::zero_warnings` — zero compiler/linter warnings (`clippy -D warnings`, `tsc --noEmit` + `biome`, `blood check`/`blood lint`).
- `compiler::exhaustive_match` — exhaustive sum-type matching without catch-all wildcards on domain enums.
- `compiler::no_core_panics` — no panics, unwraps, or unchecked indexing in core (`clippy` deny list, strict `tsc`, Blood total `apply`).

## Per-Project Level Overrides

All `arch-check` lints default to `deny`. Override individual lints or groups in `foundations/arch.toml` (`[lints]`) or via CLI `-D` / `-W` / `-A` (including `-D warnings`).

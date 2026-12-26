# Language Profile: TypeScript

Binds [`ARCHITECTURE.md`](../ARCHITECTURE.md) to TypeScript (`pnpm`, strict `tsc`, `biome`, Effect & Effect UI). Exact compiler/linter configs and `justfile` recipes live in `templates/typescript/`.

- **Upstream sources (never guess APIs):** Inspect vendored `repos/effect/` (`LLMS.md`, `ai-docs/src/90_ui/`) or `~/.pi/agent/repos/{effect,three}/` before coding; never import app code from `repos/`.
- **Tier 0 / 1+:** Pure synchronous core module(s) + thin shell at Tier 0; `pnpm` workspace packages under `packages/` declaring `"arch": { "role": "<role>" }` at Tier 1+.
- **Guardrails:** Hostless synchronous core (`arch::impure_core`, `arch::async_in_domain`), external behavior tests under `tests/` with `/** covers: <ID> */` (`arch::inline_core_tests`, `arch::test_reads_repo_files`), zero implementation comments (`arch::implementation_comment`), and ambient authority via `foundations/ambient.toml` (`arch::ungranted_ambient_authority`). Run `arch-check list --lang typescript` for active lints.
- **Escalation tools (opt-in):** `knip`, `fast-check`, Effect `TestClock` / `Layer` twins, Stryker.

# Language Profile: Blood

Binds [`ARCHITECTURE.md`](../ARCHITECTURE.md) to Blood (`workspace.blood`, `package.blood`, compiler-enforced `caps`/`Grant`, algebraic `needs`/`fails`, `service`/`layer`/`provide`). Exact configs and `justfile` recipes live in `templates/blood/`.

> **Pre-alpha note:** Blood is pre-release; do not rely on unaudited crypto/TLS packages for production security boundaries without an ADR.

- **Tier 0 / 1+:** Pure package (`caps: []`, no `needs`) + thin `entry` at Tier 0; `workspace.blood` + `foundations/arch.toml` + `blood-lint.json` at Tier 1+.
- **Guardrails:** Compiler-enforced pure core (`arch::impure_core`), explicit `fails` on `decide` (none on `apply`), ambient `caps` confined to `foundations/ambient.toml` and `workspace.blood` `grants` (`arch::ungranted_ambient_authority`), deterministic collections (`std.OrderedMap`), external behavior tests in `tests/` with `/// covers: <ID>` (`arch::inline_core_tests`, `arch::test_reads_repo_files`), and zero implementation comments (`arch::implementation_comment`). Run `arch-check list --lang blood` for active lints.
- **Escalation tools (opt-in):** `pkg/verify` property tests, seeded VM replay, `Model<S, A>` model checking, `@budget` + `blood bench`.

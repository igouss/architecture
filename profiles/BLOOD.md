# Language Profile: Blood

Binds [`ARCHITECTURE.md`](../ARCHITECTURE.md) to **Blood (`v0.0.21+`)** using `workspace.blood`, `package.blood`, compiler-enforced `caps` / `Grant`, algebraic `needs` / `fails`, `service` / `layer` / `provide`, and `pkg/verify`.

> **Pre-alpha note:** Blood is pre-1.0 (`v0.0.21`). Do not use unaudited `std.crypto` / `pkg/tls` for production security boundaries without an ADR.

## Commands

- `just check` — `blood check`, `blood lint`, `arch-check check .`
- `just check-list` — `arch-check list --lang blood` (prints exact rules and enforcement layers)
- `just gate` — `just check` + `blood test --all-reaching`

## Layout & Manifests

- **Tier 0:** Pure package (`caps: []`, no `needs`) + thin `entry` package wiring `provide { std.sys.Host }`.
- **Tier 1+:** `workspace.blood` + `foundations/arch.toml` mapping package paths to roles, with `blood-lint.json` enabling `{"lexicon": true}`.

## Compiler & Capability Guardrails

- **Pure core (`kit`, `api`, `domain`, `ports`, `app`, `memory-*`):** `caps: []` in `package.blood` and zero `needs { ... }` in `domain`/`api`—enforced natively by the Blood compiler.
- **Explicit errors (`decide` vs `apply`):** `decide` declares `fails { Rejection }`; `apply`/`evolve` has no `fails` clause (cannot refuse).
- **Ambient authority (F5.3):** Driven adapters declare only the exact `caps` (e.g. `[.Clock, .Net]`) granted in `foundations/ambient.toml`; transitive dep caps live only in `workspace.blood` `grants`.
- **Deterministic collections:** Use `std.OrderedMap` (not unseeded hash maps) in pure core.
- **Tests:** Keep domain tests in `tests/*_tests.blood` (outside `src/`), annotated with `/// covers: <ID>`.

## Escalation Tools (Add When Needed)

- Property testing & seeded replay: `pkg/verify` (`verify.property`) + `blood test --seeds 0:100 --engine vm`
- Model checking (Tier 2 sagas/coordinators): `pkg/verify` `Model<S, A>` + `explore`
- Allocation budgets: `@budget(max_heap_allocs: ...)` + `blood bench --compare`

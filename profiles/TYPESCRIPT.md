# Language Profile: TypeScript (Effect 4.x & Effect UI)

Binds [`ARCHITECTURE.md`](../ARCHITECTURE.md) to TypeScript (`pnpm` workspaces, strict `tsc`, `biome`, `effect`, `effect/ui`, Node test runner / Vitest).

## Source of Truth for Library APIs

**Never guess Effect, Effect UI, or Three.js APIs from memory or stale snippets.** Inspect the pinned read-only sources before writing code:
- **Effect core:** `repos/effect/LLMS.md` (or `~/.pi/agent/repos/effect/LLMS.md`) and `packages/` tests/types.
- **Effect UI:** `repos/effect/ai-docs/src/90_ui/index.md` (or `~/.pi/agent/repos/effect/ai-docs/src/90_ui/`).
- **Three.js:** `~/.pi/agent/repos/three/` (`$THREE_JS_DIR`).
- Vendor project copies with `devbox-subtree add-effect` (excluded from `tsconfig.json` and `biome.json`). Never import app code from `repos/`.

## Commands

- `just check` — `pnpm -r exec tsc --noEmit`, `biome check --error-on-warnings`, `node packages/checks/src/check.mjs`
- `just check-list` — prints the exact rules enforced by `packages/checks/src/check.mjs`
- `just gate` — `just check` + `pnpm -r test` + `pnpm audit --audit-level=high`

## Layout & Manifests

- **Tier 0:** Pure `.ts` core module(s) + thin shell + `node --test` unit tests (see `devbox-nix/plugins/*` for examples).
- **Tier 1+:** `pnpm` workspace packages under `packages/` with `"arch": { "role": "<role>" }` in `package.json` and strict `tsconfig.json` extending `tsconfig.base.json`.

## Compiler & Lint Guardrails

- **Strict `tsc`:** `strict`, `exactOptionalPropertyTypes`, `noUncheckedIndexedAccess`, `noImplicitReturns`, `noFallthroughCasesInSwitch`, `verbatimModuleSyntax`.
- **Biome:** Zero warnings (rules live in `templates/typescript/biome.json`).
- **Pure core (`domain`, `api`, `kit`):** Synchronous ESM only—no `node:*` imports, no `async`/`await`/`Promise`, no host globals (`process`, `fetch`, `window`, `Date`, `Math.random`).
- **Ambient authority (F5.3):** Checked against `foundations/ambient.toml`.
- **Traceability:** Annotate tests with `/** covers: <ID> */`; keep domain tests in `tests/`, outside `src/`.

## Escalation Tools (Add When Needed)

- Dead export/file/dep detection: `knip`
- Property testing: `fast-check`
- Effect / Effect UI deterministic testing: `TestClock`, in-memory `Layer`s, `HtmlPlay` / `Story.explore` (see vendored `90_ui` docs)
- Mutation testing: Stryker (`@stryker-mutator/core`)

# Language Profile: TypeScript (Effect 4.2+ & Effect UI)

Binds `ARCHITECTURE.md` and `FOUNDATIONS.md` (F1–F11) to TypeScript using **`pnpm` workspaces**, **Effect (`effect >= 4.2.0`)**, **Effect UI (`effect/ui`, `effect/ui/html`, `effect/ui/kit`, `@effect/ui-devtools`)**, **Biome**, **Vitest (`@effect/vitest`)**, **`fast-check`**, and **Stryker**.

For library APIs, agents MUST treat vendored local source (`repos/effect/LLMS.md`, `repos/effect/ai-docs/src/90_ui/`, or `~/.pi/agent/repos/effect/`) as the source of truth rather than guessing or searching the web. Never import application code from `repos/`; install dependencies via `pnpm` and vendor reference copies via `devbox-subtree add-effect`. For 3D work, match the pinned Three.js (`three-src` / `$THREE_JS_DIR`).

## 1. Workspace Layout and Manifests

- **Package manager:** `pnpm` (`pnpm-workspace.yaml` + `pnpm-lock.yaml`). Never `npm` or `yarn`.
- **Unit root:** `packages/` (plus `tests/` for workspace-level contract, simulation, model, golden, and end-to-end test packages; `repos/` for read-only git subtrees excluded from `.ignore`, `.vscode/settings.json`, `tsconfig.json`, and `biome.json`; `agent-patterns/` for distilled project pattern notes).
- **Role metadata:** Every workspace `package.json` declares `"arch"`:

```json
{
  "name": "@prod/cart-domain",
  "private": true,
  "type": "module",
  "arch": {
    "role": "domain",
    "context": "cart"
  }
}
```

Additional `"arch"` keys by role:
- `entry`: `"contexts": ["cart", "billing"]`
- `adapter-driven`: `"port": "cart::CartRepository"` (or `"kit::Metrics"`), optional `"calls": "billing"`, and for out-of-process adapters `"timeoutMs": 2000`, `"maxInFlight": 32`, `"breaker": { "failures": 5, "cooldownMs": 30000 }`
- `adapter-driving`: `"maxRequestBytes": 65536`

- **Strict TypeScript base (`tsconfig.base.json`):** Every package extends `tsconfig.base.json`:

```json
{
  "compilerOptions": {
    "target": "ES2024",
    "module": "NodeNext",
    "moduleResolution": "NodeNext",
    "strict": true,
    "exactOptionalPropertyTypes": true,
    "noUncheckedIndexedAccess": true,
    "noImplicitReturns": true,
    "noFallthroughCasesInSwitch": true,
    "noPropertyAccessFromIndexSignature": true,
    "verbatimModuleSyntax": true,
    "isolatedModules": true,
    "noEmit": true
  }
}
```

- **Biome (`biome.json`):** Enforces formatting, zero warnings, `noExplicitAny`, `noNonNullAssertion`, `noConsole` (in domain/api/core), and complexity thresholds. Per-package overrides or `packages/checks` enforce role-specific rules.

## 2. Building-Block Signatures

Domain and Api are **pure and synchronous** — they use `effect`'s `Schema`, `Data`, `Option`, `Either` (or plain discriminated unions), and **never** use `Effect` I/O, `async`/`await`, or `Promise`.

```ts
// packages/kit/src/decider.ts
export type Applied<S> =
  | { readonly _tag: "Applied"; readonly state: S }
  | { readonly _tag: "Impossible"; readonly state: S }

export interface Outcome<Fact, Request, Reply> {
  readonly facts: ReadonlyArray<Fact>
  readonly requests: ReadonlyArray<Request>
  readonly reply: Reply
}

export type Decided<Fact, Request, Reply, Rejection> =
  | { readonly _tag: "Ok"; readonly value: Outcome<Fact, Request, Reply> }
  | { readonly _tag: "Rejected"; readonly rejection: Rejection }

export interface Aggregate<State, Command, Fact, Request, Reply, Rejection, Env> {
  readonly initial: () => State
  readonly decide: (state: State, command: Command, env: Env) => Decided<Fact, Request, Reply, Rejection>
  readonly apply: (state: State, fact: Fact) => Applied<State>
}
```

- **Bounded collections (`packages/kit`):** Branded `Schema` constructors (`BoundedString(maxBytes)`, `BoundedArray(itemSchema, maxLen)`, `BoundedMap(keySchema, valSchema, maxLen)`) that validate limits on decode/parse and store entries in deterministic sorted key order (never relying on arbitrary mutation order).
- **Values & Encapsulation (F2.7 / F2.8):** Value types are branded `Schema` types or `readonly` classes with private constructors exposed only via `Schema.decodeUnknownEither` / `parse(...)` functions. `Schema` wire decoders live only in `<ctx>-api` and `<ctx>-domain/src/dto/v<N>.ts`.
- **Ports (`packages/<ctx>/ports`):** Effect 4.2 `Context.Service` + `Schema.TaggedError` with explicit failure class (`transient` | `permanent` | `refused`):

```ts
import { Context, Effect, Schema } from "effect"

export class CartRepoTransient extends Schema.TaggedError<CartRepoTransient>()("CartRepoTransient", {
  classification: Schema.Literal("transient"),
  reason: Schema.String
}) {}

export class CartRepoRefused extends Schema.TaggedError<CartRepoRefused>()("CartRepoRefused", {
  classification: Schema.Literal("refused"),
  reason: Schema.String
}) {}

export type CartRepoFailure = CartRepoTransient | CartRepoRefused

export class CartRepository extends Context.Service<CartRepository, {
  readonly load: (id: CartId) => Effect.Effect<LoadedCart, CartRepoFailure>
  readonly save: (tx: SaveCartTx) => Effect.Effect<void, CartRepoFailure>
}>()("@prod/cart-ports/CartRepository") {}
```

- **Application (`packages/<ctx>/app`):** Uses `Effect.fn` / `Effect.fnUntraced` and `Effect.gen`, depending only on `Context.Service` ports (`Clock`, `Timer`, `Ids`, `Metrics`, `<ctx>-ports`).
- **Driven adapters (`packages/adapters/driven/<tech>-<port>`):** Export `Layer.effect` / `Layer.scoped` implementing the port `Context.Service`. Out-of-process adapters wrap every call with `Effect.timeout`, an `Effect.Semaphore` bulkhead (`maxInFlight`), and a circuit breaker.
- **UI Shells (`packages/shells/<name>`):** Built with **Effect UI** (`effect/ui`, `effect/ui/html`, `effect/ui/kit`, `@effect/ui-devtools`; `@effect/ui-opentui` for TUI; `@effect/ui-native` for mobile):
  - `Html.component({ name, props?, model, message, queries?, reads?, shares? }).make(...)`
  - Messages modelled with `UiSchema.TaggedEnum`; pure `update` via `$.evolve`, `$.run`, `$.send`; side effects as `Command.make` / `Subscription.make`; reads via `Query.Service` / `Query.StreamService`.
  - Consumes `<ctx>-api` types directly (never re-declares mirrors).
  - Tested browserlessly with `HtmlPlay.make`, `Story.make`, `HtmlScene.make`, `Story.check`, and `Story.explore` using `TestClock` and in-memory `Layer`s.
- **Deprecations:** JSDoc `/** @deprecated remove after YYYY-MM-DD */`. The single allowed suppression in domain/api `src/` is `// biome-ignore lint/suspicious/noDeprecated: F11.1: until YYYY-MM-DD` (or TS checks directive matching the same date).
- **Traceability comments:** `/** covers: CELL-023, P7 */` directly above each `it(...)` / `test(...)` / `it.effect(...)`.

## 3. Rule Enforcement Map (F1–F11)

| Rules | Concrete TypeScript Enforcement |
| --- | --- |
| **F1.1** | TS AST check in `packages/checks`: `domain` and `api` import zero `node:*` modules, zero DOM/browser/process globals (`process`, `fetch`, `window`, `document`, `Date`, `Math.random`, `crypto`, `setTimeout`), and zero `Effect` runtime/IO modules |
| **F1.2** | `tsconfig.base.json` strict flags + Biome & AST check banning `any`, `as` type assertions (except `as const`), `!` non-null assertions, `@ts-ignore`, `@ts-expect-error`, `eval`, `new Function` |
| **F1.3 / F1.5** | `pnpm -r exec tsc --noEmit` + `biome check --error-on-warnings` + `packages/checks` verifying every package extends `tsconfig.base.json` and declares `"arch"` |
| **F1.4 / F1.6** | Only applicable if the repo also has WASM `guests/` (see Rust/Blood profiles) |
| **F2.1** | AST check: every `switch` / `Match.exhaustive` over a discriminated union is exhaustive (`never` check) with no `default` / `_` catch-all arm |
| **F2.2** | AST check in `domain`, `api`, `core`: no `throw`, no `!.`, no unchecked `arr[i]` (enforced by `noUncheckedIndexedAccess`), no `JSON.parse` outside `dto`/`api` schemas; integer arithmetic checked via `kit` helpers (`safeAdd`/`safeSub`/`safeMul`) |
| **F2.3** | Biome `noConsole: "error"` in `domain`, `api`, `core` |
| **F2.4** | AST check in `domain`, `api`: no `boolean` fields in interfaces/types/schemas and no `boolean` function parameters |
| **F2.5** | AST check in `domain`, `api`, `core`: no `throw`, no `Error` / `unknown` in `Effect` error channels or `Decided` rejections; only workspace `Schema.TaggedError` / tagged union rejections |
| **F2.6** | AST check in `domain`, `api`: no `new Map()` / `new Set()` / `Object.keys()` iteration without sorted `kit` `BoundedMap` / deterministic ordering |
| **F2.7** | AST check in `domain`, `api`: model and value types use `readonly` branded types or private-field classes (`#value`) constructed only via parsing constructors / `Schema` |
| **F2.8** | AST check: `Schema.decode*` / wire schemas appear only in `<ctx>-api` and `<ctx>-domain/src/dto/v<N>.ts`; value types decode only through their branded `Schema` |
| **F2.9** | AST check in `domain`: no `async`, `await`, `Promise`, `Effect.run*`, `Effect.gen`, or `Effect.Effect` |
| **F2.10** | AST check in `domain`: `apply` / `evolve` return `Applied<State>` / `State`, never `Either`, `Option`, `Effect`, `Promise`, or `undefined` |
| **F2.11** | AST check on `Command`, `Fact`, `Rejection` tagged unions against `foundations/verbs.txt`, `foundations/participles.txt`, and no `*Error` suffix on rejections |
| **F2.12** | AST/layout check: no `*.test.ts` / `*.spec.ts` inside `packages/<ctx>/domain/src/`; domain stories and tests live in `packages/<ctx>/domain/tests/` |
| **F2.13** | AST check in `api`: no tuple types (`[A, B]`) of length ≥ 2 in exported Api types (except shipped items in `foundations/contracts/`) |
| **F2.14** | AST check in `domain`, `api`: no raw `string`, `Array<T>`, `ReadonlyArray<T>`, `Map`, `Set`, `Record` in state or Api fields; use `kit`'s `BoundedString`, `BoundedArray`, `BoundedMap` |
| **F2.15** | Biome `noExcessiveCognitiveComplexity` (max `10`) + AST line-count check (max `40` lines per function) in `domain` and `kit` |
| **F3.1–F3.4** | AST check: zero `biome-ignore`/`eslint-disable`/`@ts-*` in domain/api `src/` (except F11.1 `noDeprecated` with matching date); elsewhere `biome-ignore` requires a reason; CODEOWNERS on `biome.json`, `tsconfig.base.json`, `stryker.config.json` |
| **F4.1–F4.7** | `packages/checks` over `pnpm-workspace.yaml` + `package.json` graphs: role matrix, `foundations/domain-deps.txt` (typically only `effect` pure modules), `pnpm audit` + licence check, devDependencies-only `kit-testing`, `foundations/confined.toml`, `port`/`calls`/`contexts` checks |
| **F5.3** | AST check + Biome `noRestrictedImports`/`noRestrictedGlobals` generated from `foundations/ambient.toml` per package (`Date.now`, `performance.now`, `process.env`, `node:fs`, `node:net`, `node:child_process`, `Math.random`, `crypto.random*`, `fetch`) |
| **F6.1–F6.10** | AST check on `Context.Service` ports; Vitest contract test suites (`tests/contracts/`) with `memory-*` `Layer`s, `TestClock` timeout/bulkhead/breaker proofs, and streaming byte-limit + `process.memoryUsage().heapUsed` check for `maxRequestBytes`; JSON Schema generation from `Schema` into `foundations/contracts/`; `tests/golden/` |
| **F7.1–F7.6** | CODEOWNERS; API extractor / `.d.ts` public surface diff on `foundations/protected-units.txt`; `vitest list` superset check; `tests/fixtures/foundations/`; `/** covers: ... */`; ADR `## Trade-offs` check |
| **F8.1–F8.7** | `pnpm test` (`@effect/vitest` + `fast-check`); `stryker run` on changed domain/api files (`stryker.config.json`); `tests/sim-<ctx>/` deterministic simulation & fault injection using `TestClock` + seeded `Random` + in-memory `Layer`s; `foundations/bench-budgets.toml` (`vitest bench`); `tests/stories/`; `tests/models/` exhaustive state-space exploration (`Story.explore` / bounded BFS over real `decide`, `apply`, and relay step) |
| **F9–F11** | `spec-lint`; `just demo-s<N> check`; `git log -S` `@deprecated` sunset with `CHECKS_TODAY`; `pnpm outdated --format json` freshness check; `foundations/slo.toml` + `breaches.toml` |

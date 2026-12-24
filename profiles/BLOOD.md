# Language Profile: Blood

Binds `ARCHITECTURE.md` and `FOUNDATIONS.md` (F1–F11) to **Blood (`v0.0.21+`)** using `workspace.blood`, `package.blood`, compiler-enforced package capabilities (`caps` / `Grant`), algebraic effects (`needs` / `fails`), `service` / `layer` / `provide`, `blood check` / `blood lint` / `blood test`, and `pkg/verify`.

> **Pre-alpha note:** Blood is pre-1.0 (`v0.0.21`). Unaudited crypto and TLS packages (`std.crypto`, `pkg/tls`, `pkg/http/tls`, etc.) MUST NOT be used for production security boundaries without an ADR. Where a tool does not yet exist in the Blood toolchain (specifically F8.2 mutation testing), this profile specifies the required ADR deferral and compensating checks.

## 1. Workspace Layout and Manifests

- **Workspace root (`workspace.blood`):**

```blood
Workspace {
    toolchain: "0.0.21"
    members: [
        "packages/kit",
        "packages/kit-ports",
        "packages/kit-testing",
        "packages/*/api",
        "packages/*/domain",
        "packages/*/ports",
        "packages/*/app",
        "packages/adapters/driven/*",
        "packages/adapters/driving/*",
        "packages/entry/*",
        "packages/shells/*",
        "packages/checks",
        "tests/*"
    ]
    grants: [
        // Transitive capability grants for external deps live ONLY here (F5.3)
    ]
}
```

- **Role metadata (`foundations/arch.toml`):** Because `package.blood` is a strictly typed manifest without arbitrary custom metadata sections, every workspace package is registered in `foundations/arch.toml`, and `packages/checks` verifies a 1-to-1 match with `workspace.blood`:

```toml
[[unit]]
name = "cart-domain"
path = "packages/cart/domain"
role = "domain"
context = "cart"

[[unit]]
name = "pg-cart-repo"
path = "packages/adapters/driven/pg-cart-repo"
role = "adapter-driven"
port = "cart::CartRepository"
timeout_ms = 2000
max_in_flight = 32
breaker = { failures = 5, cooldown_ms = 30000 }
```

- **Native capability enforcement in `package.blood` (F1.1 & F5.3):** Blood enforces host capabilities at compile time:
  - `kit`, `api`, `domain`, `ports`, `app`, and `memory-*` adapters MUST declare `caps: []` in `package.blood`.
  - Driven adapters that leave the process declare ONLY the exact subset of `[.Fs, .Net, .Process, .Env, .Stdio, .Tty, .Clock, .Random, .Db, .Scheduler]` granted to them in `foundations/ambient.toml` (e.g., `caps: [.Clock, .Net]`), and list matching `Dep { caps: [...] }`.
  - External packages receive zero capabilities by default; any transitive capability MUST be explicitly listed in `workspace.blood`'s `grants`.
  - Only `entry` packages (and `tests` via `test_caps`) wire `provide { std.sys.Host }` or real host layers.

- **Lint configuration (`blood-lint.json`):** Workspace root enables `{"lexicon": true}` and strict warnings-as-errors via `blood lint`.

## 2. Building-Block Signatures

Blood's `needs` and `fails` rows express the architecture directly in the type system:

```blood
// packages/kit/src/decider.blood  (caps: [])
pub enum Applied<S> {
    Applied(S),
    Impossible(S),
}

pub struct Outcome<Fact, Request, Reply> {
    pub facts: Vec<Fact>,
    pub requests: Vec<Request>,
    pub reply: Reply,
}

// Aggregate (in <ctx>-domain, caps: [])
// No `needs { ... }` clause -> compiler guarantees pure & synchronous (F1.1, F2.9).
// `decide` declares `fails { Rejection }` -> typed rejection only (F2.5).
// `apply` / `evolve` has NO `fails` clause -> compiler guarantees it cannot refuse (F2.10).
pub fn initial() -> State { ... }

pub fn decide(state: State, cmd: Command, env: Envelope) -> Outcome<Fact, Request, Reply> fails { Rejection } { ... }

pub fn apply(move state: State, fact: Fact) -> Applied<State> { ... }

pub fn evolve(move state: State, fact: Fact) -> State {
    match apply(move state, fact) {
        .Applied(next) => next,
        .Impossible(same) => same,
    }
}
```

- **Values & Encapsulation (F2.7 / F2.8):** Domain model structs and value types mark all fields `priv` and expose a `pub fn parse(raw: ...) -> Value fails { ParseFailure }` constructor. `@derive(std.Json)` wire decoders live ONLY in `<ctx>-api` and `<ctx>-domain/src/dto/v<N>.blood`, converting into domain types through `parse`.
- **Bounded collections (`packages/kit`):** `BoundedVec<T, N>`, `BoundedString<N>`, and `BoundedMap<K, V, N>` wrapping `Vec<T>`, `str`, and `std.OrderedMap<K, V>` with `priv` inner fields and fallible constructors (`fails { LimitExceeded }`). `std.OrderedMap` preserves deterministic order even across `.remove` (F2.6).
- **Ports (`packages/<ctx>/ports`, `caps: []`):** Declared as Blood `service`s with typed `fails { PortFailure }`, where `PortFailure` is an enum in the same ports package classifying every variant as `transient`, `permanent`, or `refused`:

```blood
pub enum CartRepoFailure {
    Timeout,          // transient
    Unavailable,      // transient
    CorruptRecord,    // permanent
    CircuitOpen,      // refused
}

pub service CartRepository {
    fn load(id: CartId) -> LoadedCart fails { CartRepoFailure }
    fn save(tx: SaveCartTx) -> () fails { CartRepoFailure }
}
```

- **Driven adapters (`packages/adapters/driven/<tech>-<port>`):** Implement the port as a Blood `layer` (`layer PgCartRepository: CartRepository needs { ... }`), wrapping outward calls with timeout, concurrency limit, and circuit breaker. In-memory twins (`memory-*`) have `caps: []` and provide deterministic `layer`s used in demos, stories, and simulations.
- **Entry units (`packages/entry/<name>`):** Composition root wiring real layers via `provide { ... } { ... }` (and `provide { std.sys.Host }` only at `main`).
- **UI Shells (`packages/shells/<name>`):** Built with `pkg/ui` (`ui.app.run`) or `pkg/tui`, consuming `<ctx>-api` types only.
- **Deprecations:** Doc comment `/// @deprecated remove after YYYY-MM-DD` (checked by `packages/checks` until Blood has a built-in deprecation attribute).
- **Traceability comments:** `/// covers: CELL-023, P7`.

## 3. Rule Enforcement Map (F1–F11)

| Rules | Concrete Blood Enforcement |
| --- | --- |
| **F1.1** | Compiler-enforced `caps: []` in `package.blood` for `kit`, `api`, `domain`, `ports`, `app` + custom check confirming zero `needs { ... }` in `domain` and `api` |
| **F1.2** | Custom check + `package.blood` check: zero `ffi`, `allow_ffi`, `allow_callbacks`, `@ptr`, or `std.os.Libc` outside explicitly ADR-exempt FFI adapters |
| **F1.3 / F1.5** | `blood check` + `blood lint` (zero warnings) + `packages/checks` verifying `foundations/arch.toml`, `caps`, and `blood-lint.json` |
| **F1.4 / F1.6** | Only applicable if the repo also builds WASM `guests/` |
| **F2.1** | Blood exhaustive `match` + custom check refusing `_ =>` catch-all arms on workspace enums and `SilentCatch`/`EmptyCatchSwallow` lints |
| **F2.2** | Custom check in `domain`, `api`, `core`: no `[i]` trapping index (use `get_view`/`get_cloned`), no bare `assert` outside tests, no `@overflow(wrap)` outside explicitly annotated hash/bit math |
| **F2.3** | Compiler (`caps: []` bans `std.sys.Stdio`) + custom check banning `dbg(...)` in `domain`, `api`, `core` (`dbg_in_release` / `dbg_in_external`) |
| **F2.4** | Custom check in `domain`, `api`: no `bool` fields in structs/enum variants and no `bool` parameters |
| **F2.5** | Blood typed `fails { ... }` rows + custom check ensuring every error type in `domain`, `api`, `core` is a workspace-defined enum/struct (no generic string-message error types) |
| **F2.6** | Custom check in `domain`, `api`: use `kit`'s `BoundedMap` backed by `std.OrderedMap` (deterministic across `.remove`); no unseeded `std.Map` where removal order could leak |
| **F2.7** | Custom check in `domain`, `api`: all fields on types in `src/model/` and value types are `priv` (never `pub`) |
| **F2.8** | Custom check: `@derive(std.Json)` appears only in `<ctx>-api` and `<ctx>-domain/src/dto/v<N>.blood` |
| **F2.9** | Compiler (`caps: []`) + custom check: zero `needs { ... }`, `fork`, or `Channel` in `domain` |
| **F2.10** | Compiler + custom check: `apply` and `evolve` have no `fails { ... }` clause and return `Applied<State>` / `State` (never `Option` / `Result`) |
| **F2.11** | Custom check on `Command`, `Fact`, `Rejection` enums against `foundations/verbs.txt`, `foundations/participles.txt`, and no `*Error` suffix on rejections |
| **F2.12** | Custom check: no inline `test` blocks inside `packages/<ctx>/domain/src/`; stories and tests live in `packages/<ctx>/domain/tests/*_tests.blood` (batch `"tests"`) |
| **F2.13** | Custom check in `api`: no multi-field positional tuple variants or tuple types in exported Api items |
| **F2.14** | Custom check in `domain`, `api`: no raw `Vec`, `str`, `Map`, `OrderedMap`, `Set` fields in state or Api types; use `kit`'s `BoundedVec`, `BoundedString`, `BoundedMap` |
| **F2.15** | Custom check in `domain` and `kit`: cognitive complexity `<= 10` and function length `<= 40` lines |
| **F3.1–F3.4** | Custom check: zero lint suppressions in `domain`/`api` `src/`; CODEOWNERS on `blood-lint.json`, `foundations/arch.toml`, `workspace.blood` |
| **F4.1–F4.7** | `packages/checks` reading `workspace.blood`, `package.blood`, and `foundations/arch.toml`: role matrix, `foundations/domain-deps.txt`, `package.lock` audit, `test_deps`-only `kit-testing`, `foundations/confined.toml`, `port`/`calls`/`contexts` |
| **F5.3** | **Compiler-enforced** via `package.blood` `caps`, `Dep.caps`, and `workspace.blood` `grants`; `packages/checks` verifies they match `foundations/ambient.toml` exactly |
| **F6.1–F6.10** | Custom check on `service` ports; `tests/contracts/*_tests.blood` with `memory-*` layers, `std.sys.Clock.Test` + `Clock.TestControl` paused-clock timeout/bulkhead/breaker tests, and `@budget(max_heap_allocs: ...)` / `blood profile --alloc` for `max_request_bytes`; JSON schema snapshot in `foundations/contracts/`; `tests/golden/` |
| **F7.1–F7.6** | CODEOWNERS; `blood map --sig` public API diff on `foundations/protected-units.txt`; `blood test --list` superset check; `tests/fixtures/foundations/`; `/// covers:`; ADR `## Trade-offs` check |
| **F8.1** | `blood test --all-reaching` + `pkg/verify` (`verify.property(seed:, trials:)`) |
| **F8.2** | **Deferred by ADR** until a Blood mutation-testing runner exists; compensated by high-trial `verify.property` + `verify.compare` differential tests + boundary-value tests on every limit |
| **F8.3 / F8.6** | `blood test tests/sim-<ctx> --seeds 0:100 --engine vm` (and `--replay <token>`): deterministic replay & fault-injection wrappers over `std.sys.Clock.Test`, `std.sys.Random.Fixed`, `std.sys.MemFs`, and `memory-*` layers |
| **F8.4** | `blood bench --compare` + `@budget(max_heap_allocs: ...)` against `foundations/bench-budgets.toml` |
| **F8.5** | Stories in `packages/<ctx>/domain/tests/stories_tests.blood` via `kit-testing`; custom check confirms every Command and Rejection variant is covered |
| **F8.7** | **Native model checking** in `tests/models/*_tests.blood` via `pkg/verify`'s `Model<S, A>` + `verify.spec` + `explore` driving the real `decide`, `apply`, and relay step function to `foundations/model-bounds.toml` depth |
| **F9–F11** | `spec-lint`; `just demo-s<N> check`; `git log -S` `@deprecated` sunset with `CHECKS_TODAY`; `blood pkg update --dry-run` freshness check; `foundations/slo.toml` + `breaches.toml` (metrics via `pkg/metrics`) |

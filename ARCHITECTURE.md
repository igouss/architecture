# Architecture

A short, hill-climbable guide for building maintainable software with AI agents across **Rust**, **TypeScript**, and **Blood**.

## Philosophy: Hill-Climb Under Guard

1. **Start small; escalate at the last responsible moment.** Never pay distributed-system ceremony on day 1.
2. **Tools enforce laws; prose gives heuristics.** If a rule matters enough to block work, add a check + negative fixture (`tests/fixtures/foundations/<ID>/`) whose error message tells the agent the exact fix in one sentence.
3. **Retire or relax rules deliberately.** When a check fights reality without catching bugs, change or remove it rather than working around it.
4. **Precedence:** If a checker and this document disagree, stop and reconcile them—never silently bypass a check.

## 1. Three Tiers

Pick the lowest tier that fits the project (record it in `AGENTS.md`). Promote a module or service to the next tier only when a real scaling, deployment, or reliability constraint appears.

| Tier | Typical Project | Structure | What You Skip |
| --- | --- | --- | --- |
| **Tier 0** | Library, plugin, CLI, script, infra tool | Pure core (`auth.ts`, `core.rs`, `model.blood`) + thin effectful shell + fast unit tests + 1 wiring smoke test | Port crates, outbox/relay, sagas, DTO migrations |
| **Tier 1** | Single-process app or service | One package per context (`domain/`, `ports/`, `app/`) or split crates when shared; in-memory port twins; driving/driven adapters; `entry/` composition root | Outbox/relay, cross-quantum facts, expand/contract deploys |
| **Tier 2** | Multi-quantum / distributed system | Independent quanta meeting only through published facts; transactional outbox + idempotent relay; coordinators/sagas; DTO versioned migrations; timeouts/bulkheads/circuit breakers | — |

## 2. Core Shape (All Tiers)

**Functional Core / Imperative Shell.** Keep business decisions deterministic, synchronous, and hostless; push I/O, time, randomness, secrets, and framework wiring to the outer shell (`entry/` and adapters).

For stateful domain logic (Tier 1+ or complex Tier 0 state machines), use the **Decider** shape:

```text
initial() -> State
decide(state, command, env) -> Ok({ facts, requests, reply }) | Rejected(Rejection)
apply(state, fact) -> Applied(next_state) | Impossible(same_state)
evolve(state, fact) -> State     // applies fact, discarding Impossible tag (probed by property tests)
```

- **State:** Model lifecycles as sum types; make invalid states unrepresentable. Parse untrusted inputs at boundaries into valid value types (`BoundedVec`, `BoundedString`, `BoundedMap` when limits matter).
- **No event sourcing by default:** Saved state is the source of truth; facts describe state transitions and notify subscribers.
- **Ports & in-memory twins (Tier 1+):** Declare outbound capabilities as interfaces (`trait`, Effect Service, Blood `service`). Every port gets an in-memory twin so stories, demos, and simulations run offline and deterministically.
- **Composition root (`entry/`):** Only the entry point holds ambient authority (env, config, secrets) and hands each adapter the narrowest capability it needs.

### Failure Taxonomy

| Cause | Representation | Handled By |
| --- | --- | --- |
| Malformed external input | Parse failure at boundary | Driving adapter (never reaches domain) |
| Valid input breaking a business rule | Typed `Rejection` variant | Domain `decide` (changes nothing) |
| Programming error | Made unrepresentable; otherwise defect/trap | Never disguised as a rejection |
| Outbound / host failure | Typed port failure (`transient` / `permanent` / `refused`) | App / adapter policy |

## 3. Tier 2 Escalations (Opt-In Only)

Adopt these only when a service actually needs multi-process reliability, rolling upgrades, or external durability:

- **Transactional outbox & idempotent relay:** Save `(state, handled_idempotency_keys, outbox)` atomically; deliver facts and execute `Request` effects at-least-once with idempotency keys; park items after bounded backoff retries without blocking other instances.
- **Escalation for writes:** Single aggregate → atomic coordinator → compensating saga.
- **Shipped contracts:** Evolve wire/API contracts additively; deprecate with `remove after YYYY-MM-DD`; migrate stored state via versioned DTO twins (`dto/v<N>`) + golden tests.
- **Edge stability:** Out-of-process driven adapters bound latency (`timeout`), concurrency (bulkhead), and outages (circuit breaker); driving adapters bound request size before parsing.

## 4. Machine-Checked Rules vs. Heuristics

All languages share one polyglot checker ([`igouss/arch-check`](https://github.com/igouss/arch-check)) for full cross-language parity, plus each language's native compiler/linter gate. Run `just check-list` (or `arch-check list`) in any project to print the **exact rules and enforcement layers active today**:

| ID | Rule (Enforced by `just check` / `arch-check`) | Scope |
| --- | --- | --- |
| **F1.1** | Pure/hostless core (no OS/network/clock/env I/O, no Blood `needs`/caps) | `domain`, `api`, `kit` |
| **F1.2** | No unsafe or unsound type escapes (`unsafe`, `any`, `extern`/`ffi`) | All units (except `ffi_adr`-backed FFI) |
| **F1.3 / F1.5** | Zero compiler/linter warnings; explicit role metadata | All units |
| **F2.1–F2.3** | Exhaustive sum-type matches; no panics/unchecked indexing/console output in core | `domain`, `api`, `core` |
| **F2.9 / F2.12** | Domain stays synchronous; domain tests live outside `src/` | `domain`, `kit` |
| **F3.1–F3.3** | No silent lint suppressions (`domain`/`api`/`kit`); no deprecation shims; small public API budget | `domain`, `api`, `kit`, `app` |
| **F4.1–F4.7** | Workspace dependency direction, domain dep allow-list, test deps isolated, confined vendor deps, port/quantum declarations | Workspace |
| **F5.3** | Ambient host authority confined to `foundations/ambient.toml` (synced to `clippy.toml` / Blood `caps`) | Scoped units |
| **F7.4 / F7.6–F7.8** | Negative fixtures prove checks; ADRs are current (`Accepted`/`Proposed`) with `## Revisit When` & `## Trade-offs`; no broken relative Markdown links; spec ID integrity | Fixtures, `docs/`, `spec/` |

**Hill-climbable heuristics (not hard errors by default):** prefer small functions, avoid opaque boolean flags where a named enum is clearer, add property/model tests (`proptest`, `fast-check`, `Stateright`, `pkg/verify`) and mutation tests as domain complexity grows. Promote any heuristic into `arch-check` + a negative fixture the moment it prevents a real class of bugs.

## 5. Working Loop (Humans & Agents)

1. **Work in small vertical slices:** Cut end-to-end (core + test + runnable wiring/demo) so behavior is observable early.
2. **Test behavior through a small public API:** Keep exports minimal and test only observable behavior through public entry points (`F2.12` external `tests/`). Favor a few high-signal story/invariant tests + 1 wiring smoke test over heavy internal unit tests.
3. **Run `just check` after edits** and `just gate` before merging. Fix code or intentionally update the check—never suppress silently.
4. **Stop and ask** when: requirements conflict, a new tier/dependency/public API break is needed, or fixing the same failure loops twice.

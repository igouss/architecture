# Architecture

A high-level, hill-climbable guide for building maintainable software with humans and AI agents across **Rust**, **TypeScript**, and **Blood**.

## Philosophy

1. **Start small; escalate at the last responsible moment.** Never pay distributed-system ceremony early.
2. **Tools enforce laws on code; docs stay high-level and open.** Never repeat code, configs, or implementation literals in prose. Promote a code constraint into a checker + negative fixture (`arch::missing_negative_fixture`) only when it prevents real bugs.
3. **Retire rules deliberately.** Relax or delete checks that fight reality instead of working around them.
4. **Precedence:** If a checker and prose disagree, stop and reconcile—never silently suppress.

## 1. Three Tiers

Pick the lowest tier that fits (record it in `AGENTS.md`) and promote only when a real scaling or reliability constraint appears.

| Tier | Fits | Shape |
| --- | --- | --- |
| **Tier 0** | Library, plugin, CLI, infra tool | Pure core module + thin effectful shell + fast behavior tests |
| **Tier 1** | Single-process app or service | Context packages (`domain/`, `ports/`, `app/`), in-memory port twins, adapters, `entry/` composition root |
| **Tier 2** | Multi-quantum / distributed system | Independent quanta communicating via published facts, transactional outbox/relay, coordinators/sagas, versioned DTO migrations, edge resilience |

## 2. Core Shape (All Tiers)

- **Functional Core / Imperative Shell:** Keep domain logic deterministic, synchronous, and hostless; push I/O, time, randomness, secrets, and framework wiring to `entry/` and adapters.
- **Decider shape (stateful domains):** `initial() -> State`, `decide(state, cmd, env) -> Ok({ facts, requests, reply }) | Rejected`, `apply(state, fact) -> Applied | Impossible`. Saved state is the source of truth (no event sourcing by default).
- **Failure separation:** Malformed inputs fail at boundary parsing; business-rule violations return typed `Rejection`s; programming errors are made unrepresentable; outbound failures use typed port errors (`transient` / `permanent` / `refused`).
- **Epistemic attestation (`kit`):** Separate observed facts from claims along the claim-strength lattice (`benchmark < slo < statistical < bounded_model < proof < invariant`), bind evidence to canonical `igouss/hashid` targets, and fail closed on incomplete coverage, non-valid sources, fake replay claims, or idempotency payload conflicts.
- **Ports & twins (Tier 1+):** Declare outbound capabilities as interfaces with in-memory twins so tests and simulations run offline. Only `entry/` holds ambient authority.

## 3. Tier 2 Escalations (Opt-In)

Adopt only when multi-process durability or rolling upgrades require them: transactional outbox + idempotent relay; write escalation (`aggregate → coordinator → compensating saga`); additive contract evolution with versioned stored-state DTOs; bounded edge timeouts, bulkheads, circuit breakers, and request-size limits.

## 4. Machine-Checked Lints vs. Heuristics

[`igouss/arch-check`](https://github.com/igouss/arch-check) enforces cross-language source-code lints (`arch::<lint>`) alongside each language's native compiler/linter (`compiler::<rule>`). See [`ARCH-CHECK-MAPPING.md`](ARCH-CHECK-MAPPING.md) for the enforcement breakdown, or run `arch-check list` / `arch-check explain <lint>` directly—do not mirror lint tables or flags in prose.

**Heuristics (opt-in, not hard errors):** small functions, named enums over opaque booleans, property/model/mutation testing as domain complexity grows.

## 5. Working Loop

1. Deliver in small vertical slices (core + behavior tests + runnable wiring).
2. Keep public APIs minimal and test observable behavior through public entry points (`arch::inline_core_tests`, `arch::test_reads_repo_files`, `arch::excessive_public_api`).
3. Run `just check` after edits and `just gate` before merging.
4. Stop and ask when requirements conflict, a tier/API break is needed, or a failure repeats.

# Foundations

Adapted Dec 24, 2026 from the Dec 18, 2026 standard by @Iouri Goussev · Multi-language fitness functions (Rust, TypeScript, Blood)

Every rule in this document is **checked by a tool**, and each one is a fitness function: an objective check that the architecture still has a characteristic it needs. A rule that no tool can check does not belong here; it belongs in Architecture.

Rule IDs (**F1.1–F11.3**) are identical across **Rust**, **TypeScript**, and **Blood**. Each language profile (`profiles/RUST.md`, `profiles/TYPESCRIPT.md`, `profiles/BLOOD.md`) specifies the exact compiler flags, linters, AST checks, and test runners that enforce each rule.

A spec names its own characteristics (Specification standard §5) and maps them onto these rules. A rule that protects none of the spec's characteristics — or is not yet supported by a pre-1.0 toolchain (see `profiles/BLOOD.md`) — is retired or deferred by an ADR, never silently bypassed.

| Group | Protects |
| --- | --- |
| F1 Language and compiler | portability, memory & type safety, hostless purity |
| F2 Lints and code shape | correctness, determinism, legibility for agents |
| F3 Suppression | the integrity of every other rule |
| F4 Dependencies and quanta | modularity, independent deployability, supply-chain security |
| F5 Capabilities | least authority, determinism |
| F6 Ports and contracts | evolvability of contracts |
| F7 Change control | traceability, deliberate change |
| F8 Behavioural checks | correctness, determinism, performance |
| F9 Specification | an unambiguous spec |
| F10 Slices | incremental, confirmed delivery |
| F11 Time and operation | evolvability over time, operability |

### How the checks run

The **Run** column of every rule says when it runs. A check is fixed, never bypassed.

| Run | Where | When |
| --- | --- | --- |
| **C** | `just check` | after every change; no network, no full test run, no pull request |
| **G** | `just gate` (runs C and G) | before calling a branch green |
| **PR** | CI | on a pull request: needs its labels, reviews or base branch |
| **S** | a daily schedule on main | rules that can fail with no code change |
| **L** | monitoring | against each deployed quantum, all the time |

**Messages are instructions.** Every failure names the rule ID, the file and line, and the change that fixes it in one sentence. An agent should be able to act on the message without reading this document.

**Fixtures prove the checks.** Every custom rule has fixtures that break it on purpose, and the check MUST fail on each:

- Code rules: each fixture in `tests/fixtures/foundations/<id>/` is a patch against the current tree (applied to a scratch copy with no fuzz) plus any whole new files. A stale patch fails; it is regenerated, never skipped.
- Pull-request rules: sample commits, labels and reviews as data files beside them, fed to the same code CI runs.

### Roles and logical paths

Every unit declares its role (see each language profile for the manifest field). `<root>` is `crates` in Rust and `packages` in TypeScript and Blood.

| Role | Logical path | Group name here |
| --- | --- | --- |
| `kit` | `<root>/kit` | domain |
| `kit-ports` | `<root>/kit-ports` | core |
| `kit-testing` | `<root>/kit-testing` | testing |
| `test` | `tests/<name>` | testing |
| `api` | `<root>/<ctx>/api` | api |
| `domain` | `<root>/<ctx>/domain` | domain |
| `ports` | `<root>/<ctx>/ports` | core |
| `app` | `<root>/<ctx>/app` | core |
| `adapter-driven` | `<root>/adapters/driven/<tech>-<port>` | adapters |
| `adapter-driving` | `<root>/adapters/driving/<name>` | adapters |
| `entry` | `<root>/entry/<name>` | edge |
| `shell` | `<root>/shells/<name>` | edge |
| `checks` | `<root>/checks` | tooling |
| `guest` | `guests/<name>` (separate workspace, if used) | guests |

"Domain" below means `kit` and every `<ctx>-domain`. "Core" means `kit-ports` and every `ports` and `app` unit.

## F1. Language and compiler

Domain and api units are hostless and pure, unsafe/unsound escapes are forbidden, nothing warns, and every unit carries its role's strict compiler and lint profile.

| ID | Rule | Scope | Run |
| --- | --- | --- | --- |
| F1.1 | The unit is hostless / cannot access OS or runtime I/O (Rust: `#![no_std]` + `wasm32v1-none`; TS: pure sync ESM with no host globals/`node:*`; Blood: `caps: []` + no `needs`) | domain, api | C |
| F1.2 | No unsafe or unsound type escapes (Rust: `unsafe_code = "forbid"`; TS: no `any`, no `as` assertions except `as const`, no `@ts-ignore`/`@ts-expect-error`, no `!` non-null assertions; Blood: no `ffi`/`@ptr`/`allow_ffi`) | all units except guests / explicitly ADR-exempt FFI adapters | C |
| F1.3 | Zero compiler and linter warnings | all units | C |
| F1.4 | Every guest builds as a standalone component (if the product declares components) | guests | G |
| F1.5 | Every unit carries its role's lint and compiler configuration | all units, guests included | C |
| F1.6 | Guests are checked with the same lints as the workspace | guests | G |

## F2. Lints and code shape

Fifteen rules make illegal states, panics/throws, hidden flags, untyped errors, unbounded collections, oversized functions and ambiguous coupling fail the build.

| ID | Rule | Scope | Run |
| --- | --- | --- | --- |
| F2.1 | Matching on a sum type / enum is exhaustive: no wildcard/default catch-all arm | all units | C |
| F2.2 | No panicking/throwing constructs or unchecked indexing/arithmetic in production code (test targets exempt per profile) | domain, api, core | C |
| F2.3 | No printing or debug output (`println!`/`dbg!`, `console.*`, `dbg`/`Stdio`) | domain, api, core | C |
| F2.4 | No boolean fields or boolean parameters (use domain sum types / enums) | domain, api | C |
| F2.5 | No untyped errors (every failure is a workspace-defined sum type / tagged error; no `anyhow`/`Box<dyn Error>`, no raw `Error`/`throw`/`unknown`) | domain, api, core | C |
| F2.6 | Iteration order is deterministic (no hash-randomised maps/sets in domain or api) | domain, api | C |
| F2.7 | Model and value types encapsulate their fields (no direct public mutation or unparsed construction) | domain, api | C |
| F2.8 | Deserialization re-parses through value constructors / schemas (only `api` and `domain/dto` derive/declare wire decoders) | domain, api | C |
| F2.9 | The domain is synchronous and pure (no `async`/`await`, no `Effect`/Promise I/O, no `needs { ... }`) | domain | C |
| F2.10 | `evolve` / `apply` cannot refuse (never returns `Result`/`Option`/`Effect` failure or `fails { ... }`) | domain | C |
| F2.11 | Building blocks follow their naming: commands start with a verb in `foundations/verbs.txt` (including `Record`); facts end in `-ed` or a word in `foundations/participles.txt`; no rejection ends in `Error` | domain, api | C |
| F2.12 | Domain tests are external / black-box tests (separate test files/targets, never mixed into domain source modules) | domain | C |
| F2.13 | Api types name their fields (no multi-field tuples or positional structs across boundaries, for items not yet shipped) | api | C |
| F2.14 | Every collection and string in state and Api has a declared maximum (`BoundedVec`, `BoundedString`, `BoundedMap` in `kit`) | domain, api | C |
| F2.15 | Every function in the domain is small enough to read whole (`cognitive_complexity <= 10`, `lines <= 40`) | domain, `kit` | C |

## F3. Suppression

The domain and api suppress nothing; elsewhere a suppression must give its reason, and only the owner may change lint configuration.

| ID | Rule | Scope | Run |
| --- | --- | --- | --- |
| F3.1 | No lint suppressions in `src/`, except one: handling a deprecated shipped item with a removal date matching F11.1 (`F11.1: until YYYY-MM-DD`) | domain, api | C |
| F3.2 | A suppression elsewhere uses an explicit expect/ignore directive with a mandatory reason | all other units | C |
| F3.3 | No lint is lowered outside the source (in `justfile`, build config, or CI files) | repo | C |
| F3.4 | A change to lint or mutation configuration has owner approval | `foundations/lints/`, linter configs, mutation configs | PR |

## F4. Dependencies and quanta

Every unit depends only on the roles its own role allows, vendor libraries stay in their adapter, and synchronous calls between contexts stay inside one quantum.

| ID | Rule | Scope | Run |
| --- | --- | --- | --- |
| F4.1 | Workspace dependencies follow the role matrix below | workspace | C |
| F4.2 | Domain and api depend only on the allow-list in `foundations/domain-deps.txt` | domain, api | C |
| F4.3 | Licences and security advisories pass | workspace | G |
| F4.4 | Testing units (`kit-testing`, `test`) are dev/test dependencies only | workspace | C |
| F4.5 | Vendor packages listed in `foundations/confined.toml` are confined to their named driven adapter | workspace | C |
| F4.6 | Every driven adapter names the port it implements (`port = "<ctx>::<Port>"` or `"kit::<Port>"`); a `context-<other>` adapter also declares `calls = "<other>"` | adapters | C |
| F4.7 | A synchronous call between contexts stays inside one quantum (every `entry` unit depending on a `calls` adapter lists both contexts in `contexts`) | entry, adapters | C |

**Allowed workspace dependencies.** Anything not listed is refused.

| Role | May depend on |
| --- | --- |
| `kit` | nothing in the workspace |
| `kit-ports` | `kit` |
| `api` | `kit` |
| `domain` | `kit`, its own `api`, other contexts' `api` |
| `ports` | `kit`, `kit-ports`, its own `api` and `domain` |
| `app` | `kit`, `kit-ports`, its own `api`, `domain` and `ports`, other contexts' `api` |
| `adapter-driven` | `kit`, `kit-ports`, and the `api`, `domain` and `ports` of the context it serves; a `context-<other>` adapter also the other context's `api` and `app` |
| `adapter-driving` | `kit`, `api` and `app` units |
| `entry` | every role except `shell`, `checks`, `kit-testing` and `test` |
| `shell` | `kit`, `api` units |
| `kit-testing` | `kit` |
| `test` | every role except `checks` and `shell` |
| `checks` | nothing in the workspace; nothing depends on it |

## F5. Capabilities

Components import only what their allow-list names, and ambient host authority is confined to explicitly granted units.

| ID | Rule | Scope | Run |
| --- | --- | --- | --- |
| F5.1 | A component listed as pure in `foundations/imports/pure.txt` imports no function | guests | G |
| F5.2 | Every other component imports only what `foundations/imports/<component>.txt` names | guests | G |
| F5.3 | Ambient authority (wall clock, monotonic clock, environment, filesystem, network, process, randomness, random hash seed) is confined to units granted it in `foundations/ambient.toml` (or Blood `package.blood` `caps`/`Grant`). `entry`, `shell`, `test`, `kit-testing`, and `checks` are outside this rule | `kit`, `kit-ports`, `api`, `domain`, `ports`, `app`, `adapter-driven`, `adapter-driving` | C |

## F6. Ports and contracts

Every port returns a typed result, every port has an in-memory twin passing the same contract tests, every edge adapter bounds time, concurrency and request size, and shipped contracts change only by adding or by a dated removal.

| ID | Rule | Scope | Run |
| --- | --- | --- | --- |
| F6.1 | Every port method returns a typed fallible effect/result whose error type is defined in the same ports unit (or `kit-ports`), with every variant classified as `transient`, `permanent`, or `refused` | core (ports) | C |
| F6.2 | Every imported function in product WIT worlds returns a typed `result<_, E>` where `E` is a `variant` (if components are used) | `wit/` | C |
| F6.3 | Every WIT package has a version (if components are used) | `wit/` | C |
| F6.4 | A breaking WIT change bumps the version's leftmost non-zero part | `wit/` | PR |
| F6.5 | Each adapter passes the contract tests for its port | adapters | G |
| F6.6 | Every port has an in-memory adapter (`memory-*`) that passes the same contract tests | core (ports), adapters | G |
| F6.7 | Shipped contracts change only by adding (generated schemas in `foundations/contracts/` compared against last release tag; DTO twins evolve only by adding `dto/v<N>` + migration) | api, stored-state DTO twins | PR |
| F6.8 | Data written by every supported release still loads and derives the same view (`foundations/golden/<release>/`); existing golden files are immutable | stored-state DTO twins, api | G, PR |
| F6.9 | Every driven adapter that leaves the process declares `timeout_ms`, `max_in_flight`, and `breaker = { failures, cooldown_ms }`, is granted `monotonic-clock` (F5.3), has spec backoff sum ≥ `cooldown_ms`, and proves all three under a paused clock in contract tests | adapters (`memory-` excepted) | G |
| F6.10 | Every driving adapter declares `max_request_bytes` and proves it refuses `max_request_bytes + 1` before parsing, with bounded heap overhead at the limit | adapters (driving) | G |

## F7. Change control and traceability

Protected paths need the owner, removals need an ADR that states its trade-offs, no test silently disappears, and every requirement and property is traced to a test.

| ID | Rule | Scope | Run |
| --- | --- | --- | --- |
| F7.1 | A change to a protected path (`ARCHITECTURE.md`, `FOUNDATIONS.md`, `SPEC.md`, `profiles/`, `foundations/`, `spec/` except slice status, CI files, `justfile`) has owner approval | repo | PR |
| F7.2 | A change that removes or alters a public item of a protected unit (`foundations/protected-units.txt`) comes with a new or updated ADR `docs/adr/D<N>-*.md` | protected units | PR |
| F7.3 | No test disappears or is newly skipped/ignored without owner approval | workspace | PR |
| F7.4 | Every custom rule has fixtures in `tests/fixtures/foundations/<id>/` that fail on purpose, and no fixture is stale | `tests/fixtures/foundations/` | G |
| F7.5 | Requirements and properties are traced to tests via `covers: ID1, ID2` doc comments; every requirement and property of an active or confirmed slice is covered | tests, `spec/` | C |
| F7.6 | Every ADR has a `## Trade-offs` table (`Characteristic`, `Effect` = `helps`/`costs`, `Why`) referencing existing `AC<N>` IDs | `docs/adr/` | C |

## F8. Behavioural checks

Tests and properties pass, no mutant survives in changed domain or api code, every context replays deterministically, hot paths stay in budget, and every command and rejection has a story.

| ID | Rule | Scope | Run |
| --- | --- | --- | --- |
| F8.1 | All tests pass, property tests included | workspace | G |
| F8.2 | No mutant survives in changed domain or api code (or deferred/retired via ADR where a toolchain lacks a mutation runner) | domain, api | PR |
| F8.3 | Each context replays byte-identically under deterministic simulation for every seed in `foundations/sim-seeds.txt` | each context | G |
| F8.4 | Each declared hot path in `foundations/bench-budgets.toml` stays within budget | declared hot paths | G |
| F8.5 | Every command and every rejection variant has a story running through `kit-testing`, and all stories pass | domain | C (names), G (run) |
| F8.6 | Each context recovers from injected faults (crashes at save/relay/port boundaries, port delays/failures, duplicate deliveries) with exactly-once effects, zero `invariant_violations`, and byte-identical replay | each context | G |
| F8.7 | Every saga, coordinator, and the relay is model-checked against the real `decide`, `apply`, and relay step function to the depth in `foundations/model-bounds.toml` | sagas, coordinators, relay | G |

## F9. Specification

These rules apply to `spec/` and are language-agnostic (enforced by `spec-lint` in `checks`).

| ID | Rule | Run |
| --- | --- | --- |
| F9.1 | Every ID is unique and matches its form in `SPEC.md` §2 | C |
| F9.2 | Every requirement, after its ID, starts with an EARS keyword (`The`, `When`, `While`, `If`, `Where`) and contains exactly one `shall` | C |
| F9.3 | No requirement's prose contains a vague word from `SPEC.md` §3 (whole-word, case-insensitive, outside code spans and glossary terms) | C |
| F9.4 | Every invariant is covered by at least one property | C |
| F9.5 | Every requirement and property belongs to exactly one slice, and every slice to exactly one phase; `PH0` has no slices | C |
| F9.6 | An ID never disappears or changes meaning: it may only become `retired` or `superseded` | PR |
| F9.7 | Every `[verify]` marker names its phase (`[verify PH2]`), and none remains once that phase is `gate approved` | C |
| F9.8 | Every requirement has at least one story with *Given*, *When* and *Then* | C |
| F9.9 | Every command names its implementer, facts, rejections and reply; every Api item names who it is exposed to | C |
| F9.10 | Every context has a property of kind `facts-apply` | C |
| F9.11 | Every `AC<N>` has a rank, a measurable threshold, valid fitness function IDs, and valid quantum names | C |
| F9.12 | Every Retention setting equals the integer literal constant of the same name (`SCREAMING_SNAKE_CASE`) in `<ctx>-app`'s `settings` module | C |
| F9.13 | Every view field traces back through fact fields to its origin (information completeness), and matches the view's Api type in current source | C |
| F9.14 | Every aggregate lists its invariants (`INV-<CONTEXT>-<N>`), and every context has at least one | C |

## F10. Slices

Every live slice has a deterministic demo whose output matches what was recorded, every commit belongs to one slice or tagged area, and only the owner's approval confirms a slice.

| ID | Rule | Run |
| --- | --- | --- |
| F10.1 | Every `in progress`, `awaiting confirmation`, or `confirmed` slice has a `justfile` recipe `demo-s<N>` | C |
| F10.2 | Every `awaiting confirmation` or `confirmed` slice demo runs non-interactively (`just demo-s<N> check`) and matches `spec/demos/s<N>.out` | G |
| F10.3 | Every commit names one slice ID, or one tag touching only its paths (`[spec]`, `[adr]`, `[foundations]`, `[chore]`) | PR |
| F10.4 | At most one slice per phase is active, and a slice PR opens only when all earlier slices in its phase are `confirmed` | PR |
| F10.5 | A slice becomes `confirmed` only in the merge commit of an owner-approved PR | PR |
| F10.6 | A `confirmed` slice's requirements and demo do not change unless superseded by a named later slice | PR |

## F11. Time and operation

These fitness functions can fail with no code change: a deprecated contract past its removal date, a dependency left behind, or a deployed quantum missing its service levels.

| ID | Rule | Scope | Run |
| --- | --- | --- | --- |
| F11.1 | Every deprecated Api item has a `remove after YYYY-MM-DD` date ≥ spec deprecation period from introduction, and is removed by `CHECKS_TODAY` | api | S, G |
| F11.2 | Direct dependencies stay within one major version (or one minor for `0.x`) of latest compatible release | workspace | S |
| F11.3 | Static (C): `foundations/slo.toml` references valid `AC<N>`, quantum, `foundations/metrics.txt` entry, and window. Live (L/G): no open breach in `foundations/breaches.toml` without an accepting ADR | `foundations/slo.toml`, `foundations/breaches.toml` | C, L, G |

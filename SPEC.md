# Specification standard

Adapted Dec 24, 2026 from the Dec 18, 2026 standard by @Iouri Goussev · Language-agnostic (Rust, TypeScript, Blood)

A product spec says **what** the product does and **why**, for the humans who write it and the AI agents who implement it. This standard is prescriptive: MUST, MUST NOT and SHOULD carry their RFC 2119 meanings.

| Document | Holds | Scope |
| --- | --- | --- |
| Foundations | rules a tool checks | same for every project |
| Architecture | what to build and where | same for every project |
| Specification standard (this one) | how a product spec is written | same for every project |
| Language profile (`profiles/<LANG>.md`) | concrete tooling & language bindings for Rust, TypeScript or Blood | one per language used |
| `spec/` | one product's spec, written to this standard | one product |

Architecture says how any product is built, and Foundations what the tools enforce. A spec never repeats either; it only adds what is particular to the product. Foundations F9 and F10 check this standard's rules mechanically.

## 1. Principles

Seven principles make a spec usable by a stranger and checkable by a tool.

1. **Complete for a stranger.** An implementing agent has never seen the conversation that produced the spec. Everything it needs to know about *why* is in the spec; anything missing is escalated, not guessed.
2. **Every requirement has an oracle.** A requirement that no test can check is not a requirement. It is rewritten, or moved to non-goals or open questions.
3. **Decided and open are kept apart.** A decision is stated with its reason. An open question is stated with its options and trade-off. An agent never settles an open question silently.
4. **Words are exact.** Terms come from the glossary and mean only what it says. Type names in the code match them.
5. **External facts are marked.** A claim about a third-party system that the spec cannot vouch for carries `[verify PH<N>]`, naming the phase that depends on it. It is checked against the live source before that phase's gate.
6. **Stable identifiers.** Every requirement, invariant, property, characteristic, decision, question, phase and slice has an ID. An ID is never reused; an item that ends keeps its ID with the status `retired` or `superseded`.
7. **Characteristics are chosen.** The spec ranks the few architecture characteristics that matter, and every one has a fitness function. What is not ranked is traded away first.

## 2. Identifiers

| Kind | Form | Example |
| --- | --- | --- |
| Requirement | `<PRODUCT>-<NNN>`. Each area takes a block of 20 numbers, and another block when it fills | `CELL-023` |
| Invariant | `INV-<CONTEXT>-<N>`, with the context's short name | `INV-NAMING-2` |
| Property | `P<N>` | `P7` |
| Architecture characteristic | `AC<N>`, numbered in rank order when first written | `AC1` |
| Service-level breach | `B<N>`, assigned by monitoring in `foundations/breaches.toml` | `B1` |
| Decision | `D<N>`, shared with ADRs: an ADR is the file `docs/adr/D<N>-title.md` | `D8` |
| Open question | `Q<N>` | `Q4` |
| Phase | `PH<N>` | `PH2` |
| Slice | `S<N>`, numbered across the whole spec | `S7` |
| Glossary term | the term itself, in `PascalCase` for types | `MigrationEdge` |

If the owner re-keys IDs with another generator, the spec keeps a mapping table from old to new.

## 3. Writing requirements (EARS)

Every requirement is one sentence in one of the EARS patterns, with exactly one `shall`, and at least one story under it.

| Pattern | Use for | Form |
| --- | --- | --- |
| Ubiquitous | always true | The `<system>` shall `<response>`. |
| Event-driven | a trigger | When `<trigger>`, the `<system>` shall `<response>`. |
| State-driven | while in a state | While `<state>`, the `<system>` shall `<response>`. |
| Unwanted | errors, failures, attacks | If `<condition>`, then the `<system>` shall `<response>`. |
| Optional | a configured feature | Where `<feature>`, the `<system>` shall `<response>`. |
| Complex | a combination | While `<state>`, when `<trigger>`, the `<system>` shall `<response>`. |

A requirement:

- **is observable at a port:** a command's reply or rejection, a query's answer, a published fact, a request to an outbound port, or saved state read back through a query. It is never about internal code structure.
- **names its outcome exactly**, including the rejection variant and its fields. Never "fail gracefully".
- **is atomic:** one trigger, one outcome. Two independent responses are two requirements. That a rejection changes nothing is guaranteed by the architecture and is not restated.
- **uses no vague words.** These are not allowed in a requirement's prose: *appropriate, adequate, fast, efficient, user-friendly, robust, as needed, etc., and/or, should, may, support.*
- **gives numbers with units** where it constrains time, size or rate, and says how they are measured.
- **states its unwanted cases.** Every event-driven requirement that can fail has an `If … then` sibling.
- **has at least one story** directly under it. A story is the requirement's example and becomes its first test.

```text
CELL-024 If a Name is rebound to a binding whose schema has no migration path from the current one, then the
         system shall reject RebindName with NoMigrationPath { from, to }.

  Story: Given    PublishCode cart-v1; PublishCode cart-v2; BindName shop/cart → cart-v1
         When     RebindName { name: shop/cart, to: cart-v2 }          (actor: operator)
         Then     rejected: NoMigrationPath { from: cart-v1 schema, to: cart-v2 schema }
```

A story with effects adds what the model asks for and how each request resolves:

```text
  Story: Given    …
         When     CreateInstance { cell: shop/cart, key: 42 }          (actor: operator)
         Then     facts: InstanceCreated { … }   reply: Created { key: 42 }
         Requests StartAgent { … } → resolved Ok(agent 7)
         Then     facts: AgentAttached { agent: 7 }
```

- *Given* is a list of earlier commands, so the state it builds is real.
- *When* is one command with its envelope.
- *Then* is the facts and reply, or the rejection.
- *Requests* lists each request and how the story resolves it; the *Then* after it is what the result command does.

If a story can't be written, the requirement isn't ready.

## 4. Writing the domain model

The domain model is the spec's centre, written in Architecture's vocabulary:

- **Bounded contexts:** a table of each context, what it owns, what it depends on, and its anti-corruption layers.
- **Value objects:** each with its fields, its parsing rule, and the maximum of every collection it holds (for text, in bytes). Alternatives are written as sum types (`A | B { … }`), never as optional fields or flags.
- **Aggregates:** each with:
  - its root identity
  - its lifecycle shape: immutable, written once, or full aggregate (Architecture §4.2)
  - its invariants, one per line, each with an ID, each a statement about one state; every context lists at least one (Foundations F9.14), and F8.6 checks them all on a simulation's final state
  - for a full aggregate: a transition table (from, command or fact, to), including every failure path
  - whether and where it persists
- **Commands:** a table per context: command, implementer (aggregate, coordinator or saga, Architecture §2), the facts it may record, its rejections, and its reply. Commands are an imperative verb and a noun, facts a noun and a past participle. Rejections are one variant per reason, each carrying what the caller needs to recover.
- **Coordinators and sagas:** for each, why the simpler implementer cannot keep the invariant. For a saga, its deadlines and the compensation for every failure.
- **Published facts:** each fact delivered beyond its aggregate, and who receives it: a policy, saga or projection in this context, or another context. A fact that crosses into another quantum is how the two quanta meet.
- **Facts:** each fact's fields, and where each field comes from: a command field, an Envelope value (time, actor, generated id), a port result (`port: Port.op`), or `derived:` from other named fields, never from itself. A nested field is named with a dot (`Line.quantity`). Each variant of a view names the fact that selects it (`initial` for the variant before any fact), and a variant with fields traces each one.
- **Views:** what each one answers, and who may see what in it; and for each field it shows, the fact fields it comes from. A view field with no source means the model is missing something the UI needs: find the command and fact that should carry it before writing code (information completeness, Foundations F9.13).
- **Retention:** a table `| Setting | Value |`: how long handled idempotency keys are kept, any retained fact log and its retention, how many tries the relay makes at an outbox item before parking it, and the first wait between tries (`relay backoff ms`, doubling per try), chosen so the waits add up to at least the longest breaker cooldown (Architecture §6.1). Each value is a whole number, and the code's constant of the same name (`SCREAMING_SNAKE_CASE`) must equal it (Foundations F9.12).

## 5. Architecture characteristics

The spec ranks the three to five characteristics the architecture must protect, says how each is measured, and names the fitness functions that guard it (Architecture §7). Typical ones: correctness, determinism, evolvability, performance, security, deployability, operability.

- **Ranked.** When two conflict, the higher one wins. Characteristics not listed are traded away first.
- **Measurable.** Each states its measure and its threshold, either a number with a unit ("p99 command latency under 50 ms on the reference machine", not "fast") or a quantifier (`every`, `no`, `zero`).
- **Guarded.** Each names at least one fitness function, as a comma-separated list of IDs (no ranges): rule IDs from Foundations, or one the spec defines here (a benchmark, a property, a service level for a deployed quantum).
- **Mapped onto quanta.** Quanta are named by their entry unit, or `all`. If quanta differ in what matters (one needs scale, another consistency), the spec says which characteristics apply to which quantum.
- **Carried by decisions.** Every ADR names the characteristics it helps and costs, by ID.

| ID | Characteristic | Rank | Measure and threshold | Fitness functions | Quanta |
| --- | --- | --- | --- | --- | --- |
| AC1 | Correctness | 1 | every invariant holds under any command sequence | F8.1, F8.2, F8.5, P1, P2, P3 | all |
| AC2 | Evolvability | 2 | zero breaking changes to a shipped contract | F6.7, F11.1, F2.13, F4.7 | all |
| AC3 | Performance | 3 | p99 command latency under 50 ms on the reference machine | F8.4 benchmark `place-order`; F11.3 once deployed | shop |

The rows above are an illustration of the shape, not defaults.

## 6. Writing properties

Properties are where most of the value is: examples show the code ran, properties show the invariants hold.

- Each property is a claim over *all* inputs of a generator, with the requirement and invariant IDs it covers.
- Each invariant is covered by at least one property.
- Prefer these forms, in this order of strength:
  1. model-based: the system agrees with a simple reference model
  2. round-trip: encode then decode gives back the input
  3. invariant preservation: any sequence of commands keeps every invariant
  4. metamorphic: a change to the input changes the output in a known way
  5. idempotence or commutativity
- Every context has a property of kind `facts-apply`: `decide` never emits a fact that `apply` marks `Impossible` (Architecture §2.1).
- Each property belongs to the slice that first makes it hold, and names its kind: `model`, `round-trip`, `invariant`, `metamorphic`, `idempotence`, `facts-apply` or `failure-injection`.
- A failure-injection property for every multi-step process: a failure at each step leaves a named state.
- A property may serve as a characteristic's fitness function (§5); the characteristic names it.

## 7. Planning slices

A **slice** is the unit of delivery: the smallest change the owner can run, watch work, and then confirm or refine. Every building phase is a sequence of slices.

- **Vertical.** A slice goes through a driving adapter, the application and the domain, to real or in-memory driven adapters. A slice that only adds domain code is not a slice; it is part of the slice that first makes it visible.
- **Walking skeleton first.** The first slice of the first building phase is the thinnest end-to-end path: one command through every layer, with in-memory adapters. Every later slice widens it.
- **Visible early.** Order slices so the owner sees something working as early as possible. A thin CLI over an in-memory adapter is better than a complete domain nobody can run.
- **Each slice has:**
  - **its ID and a one-line goal**, in the owner's terms
  - **its requirements and properties:** the IDs it delivers. Each belongs to exactly one slice.
  - **its demo:** the recipe `just demo-s<N>`, and what the owner should see, as an expected output or a checklist of observations. The recipe also runs non-interactively (`just demo-s<N> check`) so the gate can run it.
  - **its fixtures:** the running-example data the demo uses, and its recorded output (`spec/demos/s<N>.out`), which `just demo-s<N> check` compares against
  - **its status:** `planned`, `in progress`, `awaiting confirmation`, `confirmed`, `superseded` or `retired`
- **Small.** A slice delivers a handful of requirements, not a whole area. If its demo needs more than a few steps to show, split it.

**Phase PH0** is the spike: it answers the `[verify]` questions, writes no product code, and has no slices. Its gate is an approved ADR.

### Confirmation and refinement

- The agent opens the slice's pull request and sets the status to `awaiting confirmation`. The owner runs the demo.
- The owner **refines** by commenting. The agent changes the code, and the spec if needed, in the same pull request. Spec changes there need no separate ADR, unless they alter a decided item.
- The owner **confirms** by approving the pull request. Merging it sets the status to `confirmed`, in the merge commit (Foundations F10.5). A green gate is necessary but not enough.
- Feedback **after** confirmation is new work: a new slice, which marks the old one `superseded` if it changes what the old one showed, and takes over or retires each of the old slice's IDs. A confirmed slice is never silently reopened.
- A phase gate is the sum of its confirmed slices, plus the phase's acceptance test, its properties, its characteristics' fitness functions passing, and its `[verify]` markers cleared.

## 8. The template

A product spec has these sections, in this order. Read all of them before writing code.

```markdown
# <Product> — <one-line purpose>
<date> · <owner>

## How to read this doc
Which sections are context, which are binding, where to start, and what [verify] means here.

## 1. Purpose
### The problem        — what is wrong today, concretely
### The idea           — the approach, in a few sentences
### Running example    — named fixtures used in stories, tests and demos
### What success looks like — one observable end-to-end outcome

## 2. Background you need
The external systems and concepts an agent must understand. Third-party claims are marked [verify PH<N>].

## 3. Ubiquitous language
| Term | Meaning |    — every term the code will name

## 4. Domain model
### Bounded contexts   | Context | Owns | Depends on | Anti-corruption layers |
### Value objects
### Aggregates and their invariants   (shape, INV-*, transition table, persistence)
### Commands           | Command | Implementer | Facts | Rejections | Reply |
### Coordinators and sagas   (why, deadlines, compensation)
### Published facts    | Fact | Received by |
### Fact fields        | Fact | Field | From |
### Views              | View | Answers | Visible to |
### View fields        | View | Field | From (fact fields) |
### Retention          | Setting | Value |: idempotency keys; any retained fact log; relay tries before parking; relay backoff ms

## 5. Api, ports and flows
### Api                | Item | Kind (command, view, query, stream, published fact) | Exposed to |
### Outbound ports     — name, operations, failure enum/union (each variant transient, permanent or refused); every port effectful/async; for each that leaves the process, its timeout, concurrency limit and circuit breaker, whose refusal is a refused variant; the first shape is a sketch until its phase gate
### Inbound limits     — each driving adapter's request-size limit, in bytes
### Key flows          — each use case as numbered steps
### Components         — whether the product has components, and which are pure (or "none")
### Deployment shape   — the quanta: which contexts each entry unit deploys, which language profile (RUST, TYPESCRIPT, BLOOD) each quantum and shell uses, what runs where, and whether two versions of a quantum may run at once (if so, stored state and facts change by expand/contract)

## 6. Architecture characteristics
| ID | Characteristic | Rank | Measure and threshold | Fitness functions | Quanta |
### Hot paths          | Path | Benchmark | Budget |   — or "none declared"
### Deprecation period — how long a deprecated Api item or published fact lives before removal, as `<N> days`; at least as long as a release's stored data and clients are supported

## 7. Requirements (EARS)
Grouped by area. Each requirement has its story under it.

## 8. Properties
| ID | Property | Kind | Context | Covers | Slice |

## 9. Delivery plan
Phases strictly in order; slices strictly in order within a phase. For each phase:
- its ID, scope and status (planned, in progress, gate approved)
- its gate: its confirmed slices, its acceptance test (one scripted end-to-end test), its properties, its
  characteristics' fitness functions, its [verify] markers cleared
- its slices:
| Slice | Goal | Requirements | Demo (recipe → what you see) | Fixtures | Status |

## 10. Decisions and open questions
### Decided  | ID | Decision | Why | Helps | Costs |
             — Helps and Costs name AC IDs; each becomes an ADR (docs/adr/D<N>-title.md) before code depends on it
### Open     | ID | Question | Options | Trade-off |

## 11. Non-goals
What this version will not do, so no agent builds it "while it's there".

## 12. Product-specific working rules
Only what Architecture §8 and the active language profile(s) do not already say.

## Sources
Every external page a [verify] claim or a decision relies on.
```

## 9. Changing a spec

The spec is a protected path (Foundations F7.1); an agent changes it only in two narrow cases and otherwise proposes an ADR.

- The two exceptions:
  - an agent sets slice statuses, except `confirmed` (F10.5)
  - an agent changes the spec inside a slice's pull request during refinement (§7)
- Otherwise, an agent proposes a change through an ADR and never edits the spec directly.
- A decided item changes only through a new decision that cites the old one, which is then marked `superseded`.
- An open question is closed by moving it to Decided with its answer and reason. Delete nothing.
- A characteristic is re-ranked or dropped only by a decision. The same ADR retires any fitness function that guarded only that characteristic.
- A requirement that changes keeps its ID if its intent is the same. If its intent changes, the old ID is `retired` and a new one is issued, so tests that named the old one fail.

## 10. How an agent uses a spec

- **Before the first change:** read the whole spec, then restate the current slice's goal, its requirements and its demo.
- **While working:** implement only the IDs in the current slice. Every test names what it covers using the profile's `covers:` doc comment (`/// covers: CELL-024, P7` in Rust/Blood; `/** covers: CELL-024, P7 */` in TypeScript).
- **At the end of a slice:** run its demo, open the pull request, show the owner the command and its output, set the status to `awaiting confirmation`, and stop. Start the next slice only after the owner confirms.
- **When the spec is ambiguous, contradicts itself, or contradicts a dependency:** stop and ask one concrete question that names the IDs involved.
- **When the spec and Architecture disagree:** stop and raise it. Neither silently wins.
- **At a phase gate,** report:
  - the requirement → test mapping
  - which properties hold
  - the mutation results
  - each characteristic's fitness functions, and whether they pass
  - the `[verify]` claims checked, and what they turned out to be
  - open questions raised

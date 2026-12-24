# Architecture

Adapted Dec 24, 2026 from the Dec 18, 2026 standard by @Iouri Goussev · Multi-language core (Rust, TypeScript, Blood)

This document says **what to build and where**, for AI agents and the humans who review them. It is prescriptive: MUST, MUST NOT and SHOULD carry their RFC 2119 meanings.

Five documents govern a project:

| Document | Holds | Scope |
| --- | --- | --- |
| Foundations | rules a tool checks | same for every project |
| Architecture (this one) | what to build and where | same for every project |
| Specification standard | how a product spec is written | same for every project |
| Language profile (`profiles/<LANG>.md`) | concrete layout, signatures, manifests, lints and tools for Rust, TypeScript or Blood | one per language used |
| `spec/` | the product: glossary, contexts, aggregates, requirements, stories, slices, decisions | one product |

Naming, package layout, allowed dependencies, purity and test placement are checked by `just check`. Its messages say exactly what to change, and they are not repeated here. Run it after every change.

When documents disagree:

- **If the checker and this document disagree,** the checker wins. Stop and report the conflict; never work around it.
- **If a language profile and this document disagree,** stop and report the conflict; never work around it.
- **If the product spec and this document disagree,** neither wins. Stop and raise it.

Pattern names: Functional Core / Imperative Shell, Ports & Adapters, Decider (state-stored), sans-I/O, effects as data (as in Elm and Roc), parse don't validate, illegal states unrepresentable, constructive data modelling (Alexis King), transactional outbox, object capabilities. From evolutionary architecture (Ford, Parsons, Kua, Sadalage): fitness functions, architecture quanta, connascence, expand/contract, and the last responsible moment. For failure: deterministic simulation with fault injection (FoundationDB, TigerBeetle), crash-only software (Candea and Fox), a limit on everything (TigerStyle), stability patterns (Nygard's *Release It!*) and model checking. For the spec: information completeness from Event Modeling (Dymitruk). For legibility: complexity budgets.

**The architecture is meant to change, under guard.** Every rule in Foundations is a fitness function protecting a characteristic the spec names (§7). Change is incremental (slices), guided (the checks), and deliberate (ADRs that state their trade-offs). A rule whose characteristic no longer matters is retired by an ADR, never worked around.

**There is no event sourcing.** Saved state is the only source of truth. Facts are recorded with the state that produced them, delivered to whoever needs them, and are not kept as a log unless the spec asks for one (§4.3).

## 1. Shape, units and quanta

The domain sits at the centre, pure and synchronous; the application runs it; adapters connect it to the world; entry points host and wire it.

In this document, **unit** means a Cargo crate in Rust, a `pnpm` workspace package in TypeScript, or a Blood package in Blood. Exact root directories (`crates/` vs `packages/`) and manifest formats are defined in each language profile.

*Diagram: The pure domain sits inside the application; only facts cross between quanta (shape of one quantum · its layers, and what crosses its edge)*

Quantum A: entry unit (hosting, auth, wiring)\
Driving adapters · HTTP, CLI, queue, turned into Api calls\
Application (effectful / async)\
Runtime · load, decide, evolve · save with outbox, reply\
Relay · views, facts, requests · at least once, in order\
Domain (sync, pure, hostless) · aggregates, coordinators, sagas, policies\
Driven adapters · one per technology; an in-memory one for every port\
Quantum B · receives published facts, · never called directly\
Components · reached only through · a driven adapter\
ports\
facts\
component boundary (e.g. WIT)

Requests come in through driving adapters; the runtime saves state and outbox together; the relay updates views, delivers facts and runs requests through ports to driven adapters. Another quantum hears only published facts.

| Role (logical path) | Owns | Never owns |
| --- | --- | --- |
| `kit` (`<root>/kit`) | The building-block interfaces (§2), the shared kernel (values every context uses, such as hashes, ids and versions), the standard requests (`ScheduleAt`), and the bounded collections (`BoundedVec`, `BoundedString`, `BoundedMap`) | Any business concept of one context; test tooling |
| `kit-ports` (`<root>/kit-ports`) | The infrastructure ports every context shares (`Clock`, `Timer`, `Ids`, `Metrics`) and their failure types | Any context's own needs |
| `kit-testing` (`<root>/kit-testing`) | The story runner and test helpers. A dev/test dependency only | Anything production code uses |
| `<ctx>-api` (`<root>/<ctx>/api`) | The context's published contract: its commands, replies, rejections, views, query parameters, stream items, published facts, and the values they carry | Behaviour, beyond each value's parsing constructor |
| `<ctx>-domain` (`<root>/<ctx>/domain`) | The model: state, values, aggregates, coordinators, sagas, policies, views' derivation, the DTO twins of stored state, and the stories | Hosting, storage, transport, telemetry, secrets, time, async / host I/O |
| `<ctx>-ports` (`<root>/<ctx>/ports`) | The port interfaces and their failure types | Implementations |
| `<ctx>-app` (`<root>/<ctx>/app`) | The runtime and relay for this context's model, the Envelope builder, failure policy | Business decisions |
| `adapter-driven` (`<root>/adapters/driven/<tech>-<port>`) | One implementation of one port, named for the technology: timeouts, bulkheads, circuit breakers, telemetry. A `context-<other>` adapter (`calls = "<other>"`) implements a port by calling another context's application | Business decisions. Its vendor's types never leave the unit |
| `adapter-driving` (`<root>/adapters/driving/<name>`) | Turning transport (HTTP, CLI, queue) into Api calls, and rejections into responses | Business decisions |
| `entry` (`<root>/entry/<name>`) | Hosting, authentication, configuration, wiring adapters to ports for one or more contexts | Logic |
| `shell` (`<root>/shells/<name>`) | A UI. Uses Api types only | Its own copies of Api types |
| `checks` (`<root>/checks`) | The custom checks behind `just check` and `just gate` | Runtime code |

A new bounded context gets all four of `<ctx>-api`, `<ctx>-domain`, `<ctx>-ports` and `<ctx>-app`. Contexts share an entry point only when they deploy together. Never put a second context inside an existing context's units.

**An architecture quantum** is what deploys independently: one entry unit and the contexts it lists. A quantum is named by its entry unit's name. Inside a quantum, contexts may call each other synchronously. Between quanta, they meet only through published facts, so one quantum can be deployed, scaled or fail without the other.

Other directories: `guests/` and `wit/` (only if the product has WASM components), `spec/`, `docs/adr/`, `foundations/`, `tests/` (contract, simulation, model and end-to-end tests), and `demos/` (the data each demo uses; a demo's runnable entry is an entry unit).

## 2. Building blocks

Eighteen kinds of building block cover every write, read and effect; pick the first one whose "Pick it when" fits.

| Kind | It is | It is not | Pick it when |
| --- | --- | --- | --- |
| **Value** | An immutable type, valid by construction (`Money`, `Email`). Its constructor parses and returns a typed failure | A record with public fields anyone can fill with garbage | A primitive has rules or units |
| **Id** | The key of one aggregate instance | A database row id | You add an aggregate |
| **Command** | The contract: input, the facts it may record, its rejections, its reply | Logic. It names what can happen, not how | Someone *asks* for something that may be refused |
| **Fact** | What became true, in the past tense, defined beside its command. Every change of state is a fact | A notification, a request, or a diff of the state struct | Always: `evolve` changes state only by applying facts |
| **Rejection** | An expected "no", one variant per reason, carrying the data the caller needs to react | An infrastructure failure or a bug | A business rule can refuse the command |
| **Aggregate** | A consistency boundary. Decides the commands that concern only itself; `evolve` folds its own facts into its state | A table, an entity graph, or a god object | Invariants must hold *within one key* |
| **Coordinator** | A stateless decider over several aggregate instances that must change atomically. It declares the keys it needs | A way to dodge aggregate design | An invariant spans keys and must be atomic (a transfer between two accounts) |
| **Saga** | A stateful process across commands and time: waits, deadlines, compensation. It is an aggregate whose commands come from facts, results and deadlines | A distributed transaction | The reaction needs memory, timeouts or undo |
| **Policy** | A stateless rule: *when* fact F, *then* send command C | A place for state, waiting or retries | The reaction depends only on the fact |
| **View** | A read model keyed for lookup, derived from saved state, recording the version it reflects per key | A source of truth for decisions | Someone needs to read current state |
| **Projection** | A derived shape built from delivered facts (a search index, a report) | A place for decisions, or a record of truth | The read shape isn't a keyed lookup |
| **Query** | A parameterised read over one or more views | A write path | A read needs arguments beyond a key |
| **Stream** | A live push of a view's changes to a client | Polling | The UI must update without asking |
| **Request** | An effect the model wants performed, as data, with an id. The model also defines, per kind of request, a pure function from the port's result to the command that brings it back | A call. The model never performs it | The model needs the outside world to act |
| **Port** | An interface (Rust `trait`, TS `Context.Service`, Blood `service`) for a capability outside the model (storage, payment, email, time) | An implementation | The application needs something the model cannot compute |
| **Envelope** | Who is acting, plus the request-scoped values a command may read: time, generated ids, idempotency key | Business rules | Authorization input, actor identity, time |
| **Api** | The context's published contract (the `<ctx>-api` unit), and to whom each item is exposed | Everything in the model | A client or another context needs it |
| **Model** | The wiring: which aggregates, coordinators, sagas, policies, views and projections exist | Logic | Always exactly one per context |

**Escalation order for writes:** aggregate → coordinator → saga. Use the first one that can keep the invariant.

- A **coordinator** means the invariant needs atomicity across keys. Its keys are saved in one transaction (§6.1).
- A **saga** means you accept eventual consistency. You MUST write the compensation, and a story for every failure path. Sagas and coordinators are model-checked (Foundations F8.7): because the domain is pure, the model runs the real `decide` and `apply`, and it drives the relay through the relay's own step function, so the model cannot drift from the code.

### 2.1 The signatures

Conceptual contract (see each language profile for exact syntax):

```text
// Aggregate (and saga)
initial() -> State
decide(state: State, command: Command, env: Envelope) -> Result<Outcome, Rejection>
apply(state: State, fact: Fact) -> Applied<State>    // the one exhaustive match over (state, fact)
evolve(state: State, fact: Fact) -> State            // provided by kit: apply, tag discarded
Applied<S> = Applied(S) | Impossible(S)              // in kit
Outcome    = { facts: List<Fact>, requests: List<Request>, reply: Reply }

// Coordinator
keys(command: Command) -> Keys                       // which instances to load
decide(states: Loaded, command: Command, env: Envelope) -> Result<Coordinated, Rejection>
Coordinated = { facts: List<Tagged>, requests: List<Request>, reply: Reply }
// Tagged: a sum type the model defines, one variant per aggregate kind, carrying that kind's key and fact
```

- `decide` is deterministic and pure. Time, ids, randomness and the actor arrive in the Envelope or the command.
- `decide` only emits facts that are valid for the state it saw. `evolve` only applies facts: it never re-validates and never refuses. If it meets a fact that can't apply to the state, `apply` returns `Impossible` with the state unchanged, `evolve` carries on, and a property (`kit-testing`'s `facts_apply`) proves `decide` never produces that pair. The tag is what makes "could not apply" distinguishable from "applied, nothing changed".
- **A rejection changes nothing.** Nothing is saved, published or requested. Requirements need not say so.
- **Written-once aggregates** have one fact (`…Created`); `evolve` maps it onto the initial state.
- An append-only record kept by an aggregate (a history, a ledger, a hash chain) is part of its state, appended by `evolve`. A lifecycle state the record does not show (such as *suspended*) is still state, and is still saved.
- **Time-based behaviour:** a saga asks for a wake-up with the standard request `ScheduleAt { at, command }`. The relay executes it through the `Timer` port (in `kit-ports`) and sends `command` back when `at` arrives.

## 3. Procedure for a new requirement

Every requirement goes story first, then names, then code, then `just check`; this happens inside a slice (§8). Work in order:

1. **Write the story first.** *Given* earlier commands, *when* a command with its envelope, *then* the facts, requests and reply, or the rejection; then how each request resolves and what follows. If you can't write it, the requirement is unclear: ask, don't guess.
2. **Name the command.** An imperative verb and a noun (`WithdrawMoney`). One user intent is one command. Never add a flag that makes one command do two things.
3. **Name the facts.** A noun and a past participle (`MoneyWithdrawn`). Put in what a future reader needs without today's code, including values derived at decision time.
4. **List the rejections.** One variant per way the business says no, each carrying what the caller needs to recover (`InsufficientFunds { available }`).
5. **Choose the implementer,** by the escalation order.
6. **Implement `decide`, then `apply`.** Each is a dispatch: one small function per command or per fact, within the complexity budget (Foundations F2.15).
7. **Reads:** add or extend a view. Add a query only if a key lookup isn't enough, and a stream only if the UI needs push.
8. **Reactions:** a policy if stateless, a saga if not.
9. **Effects:** a `Request` for each effect, and the pure function from its port's result to the command that brings the result back (a `Record…` command, such as `RecordCharge`). If it needs a new capability, add a port in `<ctx>-ports`, its in-memory adapter (used by demos and simulation), and later the real adapter. Both pass the same contract tests.
10. **Expose it:** add a type to `<ctx>-api` only if a client or another context needs it. The Api is the whole public contract; everything else may change freely.
11. **Run `just check`** and make it green. Suppress nothing.

## 4. Modelling rules

State is a sum type per lifecycle, aggregates are small, shipped contracts only grow until a dated removal, and only the weakest coupling crosses a boundary.

### 4.1 State

- **One sum type per lifecycle.** Each variant is a state the business recognises, named in the spec's words, carrying exactly the data true in that state.
- **Alternatives are variants.** An optional field that is "absent when it's the other kind of thing" is a hidden sum type. So is a boolean flag. Rights, permissions and modes are sum types / enums.
- **Typestate inside variants.** Each variant wraps a dedicated record/struct. A legal transition is a function/method that consumes it and returns the next state's type. If a transition isn't defined, it isn't legal.
- **Model the domain, not the screens.**
- **Construct, don't restrict.** Prefer a shape in which a wrong value cannot be written over a broad type guarded by a check. "At least one" is `{ first, rest }`; "exactly one of" is a sum type; data present together is one record. Restrict (encapsulated fields + parsing constructor / schema) only when no shape can say the rule, such as an email address or a numeric range, and keep that check in one small module (Foundations F2.7).
- **One fact, one place.** State never stores what can be derived from other state: a cart keeps its lines, not also their total. A derived value is computed when read. Each aggregate has a property that every value a view shows is derived from state that holds it once.
- **Nest what must exist.** A reference that must always resolve is held, or is the key of the collection it points into, never an id looked up elsewhere. An id across aggregates may dangle by design; say so in the story.

### 4.2 Aggregates

- **Small.** If two pieces of state share no invariant, they belong to different aggregates. Wanting to load a collection of children inside an aggregate usually means the children are aggregates.
- **Shape by lifecycle:** immutable once created → a value (one parsing constructor, no transitions); written once → an aggregate with one fact (§2.1); has a lifecycle → a full aggregate (§2.1).
- **One key, one ordered history.** Commands for one instance are handled one at a time, in order. Nothing may rely on ordering *across* instances; that is what coordinators and sagas are for.
- **Decide on state, not on reads.** `decide` sees only its own state (or, for a coordinator, the states it declared) and the envelope. If it needs data from a view, either the invariant is in the wrong aggregate, or the data travels in the command and is accepted as possibly stale. Say which, in the story.

### 4.3 Contracts that outlive the code

A contract is **shipped** once it is in a release.

- **Api types and published facts:** never rename, remove or reshape a shipped one. To change a meaning, add a new version beside the old one, and handle both.
- **Retiring a shipped item:** mark the old version deprecated with `remove after YYYY-MM-DD` (exact syntax per language profile), at least the spec's deprecation period ahead. A check fails once the date passes (Foundations F11.1), so contracts that only grow are pruned on schedule. Code that must still handle the item until then carries the one allowed suppression naming F11.1 and the same date (Foundations F3.1).
- **A new rule does not reshape a shipped contract.** A shipped item that breaks a newer rule is deprecated, with a compliant replacement beside it.
- **Stored state** is the state, the handled keys with their replies, and the outbox. Its shape changes only through a migration, a pure function from the old DTO twin to the new, with properties, run explicitly.
- **The deprecation period covers the support window.** A deprecated item is removed only once no supported release's stored data or clients still use it (Foundations F6.8).
- **Expand, then contract.** If the spec allows two versions of a quantum to run at once (a rolling deploy), a change to stored state or a published fact takes two releases: first add the new form and write both, then, once nothing reads the old form, remove it.
- **Wrong state is corrected by a command** whose facts put it right. An append-only record in state is never edited.
- **History is not kept by default.** Views are rebuilt from saved state. A projection that needs past facts gets them from history the aggregate keeps in its state, or from a retained fact log that the spec declares explicitly, with its retention, for that projection. Neither is a source of truth for decisions.

### 4.4 Rejection, bug or infrastructure

| Who can cause it | What it is | Where it lives |
| --- | --- | --- |
| A caller, with malformed input | a parse failure | the Api value's parsing constructor / schema; the driving adapter answers it, and it never reaches the application |
| A caller, with valid input | a rejection | a `Rejection` variant, with a story |
| Only a programming error | a bug | made unrepresentable with types. One that still happens at run time traps/defects and fails the request; it is never turned into a rejection or a success |
| The infrastructure (a timeout, an unavailable store) | an infrastructure failure | the port's failure type, handled by the application's failure policy |

### 4.5 Coupling across boundaries

Coupling is measured as connascence: what must change together. Strong forms stay inside a context; only the weakest cross a boundary (a context, a quantum, a component).

| Form | Inside a context | Across a boundary |
| --- | --- | --- |
| Name and type (agree on names and types) | allowed | the only forms allowed |
| Meaning (agree on what a value means: a sentinel, a magic string) | avoid | refused: use an Api sum type / enum |
| Position (agree on order: tuples, positional fields) | allowed | refused: a type with more than one field names them |
| Algorithm (both sides compute the same thing) | allowed | refused: one side computes, the other receives the result |
| Timing and execution order (both sides must act together) | allowed | only inside one quantum; between quanta, refused |

### 4.6 Authorization and personal data

- **Entry points authenticate; the domain authorizes.** The actor arrives in the Envelope, `decide` checks it, and a refusal is a rejection. Views also restrict what each actor can see.
- **Personal data** lives in values that can be erased or encrypted per person. Store a reference, not raw personal fields, wherever a reference will do.

## 5. Bounded contexts and quanta

Contexts meet only through each other's Api types: synchronously inside one quantum, through published facts between quanta.

- The spec names the contexts. Each is its own four units, in its own words.
- A context never reaches into another's internals. Contexts meet only through the other's `<ctx>-api` types:
  - **calling its commands and queries,** only when both are in one quantum: the caller declares a port for what it needs, in its own words, in its `<ctx>-ports` (`Billing`). A `context-<other>` driven adapter implements it by calling the other context's application. To the caller, the other context is just another port.
  - **receiving its published facts,** which a policy or saga in the receiving context turns into its own commands.
- **A context's stored state is its own.** Only its repository adapter reads or writes it; another context never reads its tables, even inside one quantum.
- **An anti-corruption layer** is the driven adapter for an external system whose model differs from ours. It translates both ways. No vendor type, identifier scheme or error crosses it.

## 6. Application, ports and adapters

The application loads, decides, evolves and saves each command with an outbox in one atomic write; a relay then delivers facts and executes requests at least once.

### 6.1 The runtime

For each command:

1. **Envelope.** The entry point authenticates; the driving adapter passes on the authenticated actor and the caller's idempotency key. The runtime adds the time (from the `Clock` port) and generated ids (from the `Ids` port), once per command: a retry after a version conflict reuses the same envelope, so it decides the same.
2. **Load** the instance and its version (a per-key counter kept by the repository), or start from `initial()`. A coordinator loads every key from `keys(command)`.
3. **Idempotency.** If the loaded instance has already handled this key, return the reply saved with it, and stop. Handled keys and their replies are saved with the state, for a retention the spec sets.
4. **Decide.** A rejection is returned at once; nothing else happens.
5. **Evolve** each fact into the new state.
6. **Save** the new state, the handled key with its reply, and an **outbox** of the facts to publish and the requests to execute, in one atomic write, on condition that the version hasn't changed. A coordinator saves all its keys in the same transaction, through the repository's unit-of-work operation. On a version conflict, start again from step 2, at most three times.
7. **Reply** with the reply and the version written for each key, so a later query can ask for "at least this version". The version is the runtime's, added around the domain's reply.

The application's answer is `Result<Replied, Failure>`. `Failure` is the application's own sum type: `Rejected(Rejection)`, `Conflict` (the retries ran out), or `Unavailable` (a port failure the failure policy could not turn into anything else).

Every outbox item has an id: its key, the version that recorded it, its index in that save, and its receiver (`cart-42/2/1/billing`), because a fact becomes one item per receiver. Facts and requests share one sequence per save: facts first, then requests, each in the order `decide` returned them. The **relay** works through the outbox, at least once, in order per instance and receiver (a policy, saga, projection, subscribing context, or a request's port, each a separate lane). It moves one lane head at a time, through one step function that both the relay loop and the model checker call (Foundations F8.7):

- it updates every view that the saved state affects, recording the version
- it delivers each fact to the policies, sagas and projections that react to it, and to any other context that subscribes, with an idempotency key derived from the item id
- it executes each request through its port, passing an idempotency key derived from the request id **to the port call itself**, so a retried call never repeats the effect (a second charge); then it maps the result to its command and sends that, with the same key

So delivery may repeat, and every reaction is idempotent through those keys.

**Results are commands from the relay.** The relay acts as `Actor::Relay` (or tagged equivalent), an actor the Envelope builder sets and a driving adapter can never claim. A model refuses a result command (`Record…`) from any other actor, with a rejection, so no client can forge a result. A result command the model rejects is still delivered: the rejection is counted and reported, and a story covers it wherever the model can reach that rejection.

**Failures.** A port call ends in one of three classes, which each port failure type marks on every variant: **transient** (the call may succeed if tried again), **permanent**, or **refused** (an open circuit breaker turned the call away without making it, §6.2). A permanent failure is a result like any other: it is mapped to its command, and the model decides what follows. A transient failure is retried, waiting between tries a backoff that doubles with each try, timed through the `Timer` port so a simulation controls it. The spec sets the first wait (`relay backoff ms`) so that the waits between one item's tries add up to at least the breaker's cooldown (Foundations F6.9): an item's tries then span a whole outage window instead of a few seconds. The relay records each try in the outbox **before** it makes the call, and parks an item instead of calling once every allowed try has started (the spec sets how many). So a crash at any point can neither lose the count nor retry forever. A crash after a successful call still uses up a try; the port's idempotency key makes the next call return the earlier result. A refused call is no try: the relay takes back the try it recorded, in a second write, and waits out the cooldown through the `Timer` port. A crash between those two writes counts one refusal as a try; that over-count is accepted. A **parked** item is kept, never dropped and never retried forever. It holds back the later items of its own lane for that instance, so order holds; other lanes and instances carry on, so one unreachable subscriber stops nothing else. An operator re-queues a parked item with a command that is authorized (an operator role) and recorded (the person, from the envelope's actor, and when); its try count starts again from zero. The runtime and relay report conflict retries, relay lag (in items waiting), parked items, rejected results and invariant violations through the `Metrics` port, under the names listed in `foundations/metrics.txt`, and the spec may set service levels on them (Foundations F11.3).

### 6.2 Ports and adapters

- **Ports are declared** in `<ctx>-ports`, named for the need (`CartRepository`, `Payments`), never for the technology. Every driven port is effectful/async (per language profile), the repository included, so a real store or remote dependency changes no caller. Only the domain stays pure and synchronous. Each port returns a typed failure union/enum defined in the same ports unit.
- **The repository port** loads `(State, Version)` with the handled keys, and saves state, handled keys, replies and outbox atomically; the relay's outbox reads and writes go through it too. Its unit-of-work operation saves several keys at once.
- **Shared infrastructure ports** (`Clock`, `Timer`, `Ids`, `Metrics`) live in `kit-ports`, so their adapters serve every context. Time and generated ids come only from them, so a simulation seeds both; metrics leave only through `Metrics`, so a test can compare what is exported with `foundations/metrics.txt`.
- **The entry unit is the composition root.** It alone holds ambient authority: it reads configuration and secrets, and hands each adapter the narrowest handle it needs (one origin, one store namespace, its own credential). Never pass an adapter a whole configuration struct, a general-purpose client or another adapter's secret. Only adapters explicitly granted an authority under Foundations F5.3 touch host resources themselves.
- **Stored state** is written through its DTO twin in the domain's `dto` module, converted through a fallible parser/schema, so loading re-parses every value.
- **Failure policy.** For every port failure, the application states what it becomes: a rejection, a bounded retry, or a degraded result that reports the failure. Never silence.
- **Driven adapters** translate and parse; they never decide. Timeouts, bulkheads, circuit breakers and backpressure live here; retries belong to the relay (§6.1). They wrap each port call so the application only ever sees the port's declared outcomes.
- **Every port has an in-memory adapter** that passes the same contract tests as the real one. Demos and simulations use it until the real one exists.
- **Telemetry** is emitted around the model, by adapters and the runtime. The model never logs.
- **Driving adapters and shells** use `<ctx>-api` types for every request and response. If a type is missing, add it to the Api; never define a mirror. Shells in another language use types generated from the Api schemas in `foundations/contracts/`. A driving adapter refuses a request over its declared size before parsing it (Foundations F6.10): bounded types limit the values, not the parser's buffers.
- **Reads come from views,** through queries or streams. An optimistic UI reconciles against the view: the view is the truth for the client.
- **WIT / component boundaries** are only for untrusted, pluggable, or cross-language components, never between a product's own internal layers.
- **A limit on everything.** Every collection in state and in the Api has a maximum the spec states, held by a bounded type (Foundations F2.14). A query returns pages of a bounded size; every queue, channel and relay batch has a capacity; every driving adapter has a request-size limit (Foundations F6.10). An unbounded thing is a defect waiting for enough data.
- **Stability at every outward call.** A driven adapter that leaves the process has a timeout, a concurrency limit (a bulkhead, so one slow dependency cannot take every worker) and a circuit breaker that fails fast while the dependency is down (Foundations F6.9). A timeout or a full bulkhead is a transient failure; the open breaker's refusal is the refused class, which the relay waits out without counting it as a try (§6.1).
- **Crash-only.** The runtime and relay have no shutdown path: stopping is crashing, and starting is recovering. Nothing they need survives only in memory, so a crash at any point loses no effect and repeats none (Foundations F8.6). What does live only in memory, such as a circuit breaker's state, is a cache: a restart starts it afresh, and that loses nothing.
- **Limits are tested at the edge.** Every limit in a value type has a test at the limit and one past it. A story's numbers give a different result under each arithmetic operator: 90 + 9, not 98 + 1.
- **Effects are tested** by asserting the requests made, resolving them with chosen results, and asserting what follows. An effect policy (live, recorded, denied) is a value passed in, never a global switch.
- **Determinism.** The runtime and relay can run single-threaded with a simulated clock and in-memory adapters, so a seeded simulation replays exactly. Two runs of one seed give byte-identical traces. A demo that must print the same output every run uses the same deterministic clock.

## 7. Characteristics and fitness functions

The spec names the three to five architecture characteristics that matter most, in priority order, and every one of them is guarded by at least one fitness function.

- **Characteristics are chosen, not assumed.** The spec says how each is measured. When two conflict, the higher one wins, and the lower one is the first traded away.
- **Each characteristic has fitness functions:** the Foundations rules that protect it, plus any the spec adds. A characteristic with no fitness function is a wish.
- **Decide at the last responsible moment.** A decision is made when code first depends on it, not before. Until then it stays an open question, so it is made with the most information.
- **Every decision is a trade-off.** An ADR names which characteristics it helps and which it costs.
- **Rules are retired, not bypassed.** When a characteristic stops mattering, an ADR retires the rules that guard only it.

| Kind of fitness function | What it checks | Examples here |
| --- | --- | --- |
| Atomic, triggered, static | one property of the code, on every change, against a fixed threshold | most of Foundations: lints, capability/dependency rules, naming |
| Holistic | the whole system working together | deterministic simulation with injected faults (F8.3, F8.6), model checking of sagas, coordinators and the relay (F8.7), slice demos (F10.2), contract tests (F6.5, F6.9) |
| Time-based | fails when a date passes, with no code change | deprecation sunsets, dependency freshness (F11) |
| Continual | a running quantum, all the time | latency and error budgets, relay lag, parked items, once deployed (F11) |
| Manual | a person's judgement, recorded | the owner's confirmation of a slice (F10.5) |

### 7.1 Performance

- **Correctness first.** Optimise a path only once it is declared hot, has a benchmark and has a budget.
- **Placement first.** Keep frequently-called code in one process. Cross a process or component boundary once per interaction, not once per item.
- **State moves / avoids redundant copies.** In Rust and Blood, `evolve` takes state by move/value; in TypeScript, immutable structural sharing avoids mutating prior snapshots.
- **Direct beats durable when durability isn't needed.** Pure computation runs on the fastest executor available.

## 8. Working as an agent

An agent works one verifiable slice at a time, follows the procedure for each requirement, and stops to ask whenever the design, the spec or a trade-off is in doubt.

- **Read the whole spec first.** Restate the current slice's goal, requirements and demo before your first change.
- **Work in verifiable slices** (Specification standard §7). One slice at a time; build nothing from a later slice or phase.
  - A slice cuts through every layer it needs: a driving adapter, the application, the domain, and driven adapters (in-memory until the real one exists). Domain work with nothing to run is not a finished slice.
  - It ends with a demo the owner runs (`just demo-s<N>`), whose output shows the behaviour, not a description of it. It prints owner-facing text, never raw debug dumps of facts or state, so a later additive change does not alter a confirmed slice's demo.
  - Then open the slice's pull request, mark the slice `awaiting confirmation`, and wait. The owner confirms it by approving the pull request, or refines it. Refinement stays in the slice until it is confirmed.
  - Choose the path that lets the owner see something earliest, even a thin CLI over an in-memory adapter.
- **Follow the procedure** in §3 for each requirement in the slice. Write properties alongside the code they constrain.
- **When a check fails,** the code is wrong, not the check. If you believe the check is wrong, propose that like any other change to a protected path.
- **Loops.** If a fix-and-check cycle on the same problem fails twice, stop and escalate with a summary.
- **Decisions.** Record every decision the spec doesn't already make as an ADR (`docs/adr/D<N>-title.md`), with the alternatives you rejected and a `## Trade-offs` table, `| Characteristic | Effect | Why |`, one row per `AC<N>` the decision helps or costs.
- **At the end of a slice,** show the demo command and its output, and list the requirement IDs it delivers.
- **At a phase gate,** report:
  - the requirement → test mapping
  - which properties hold
  - mutation results for changed domain and api code
  - each characteristic's fitness functions, and whether they pass
  - the `[verify]` claims checked, and what they turned out to be
  - open questions raised

### 8.1 When to stop and ask

- The spec is ambiguous, contradicts itself, or contradicts what you find in a dependency.
- The requirement needs a new **kind** of building block, a new unit, or a new dependency.
- An invariant seems to need atomicity across aggregates, and you aren't sure a coordinator is justified.
- A shipped Api type, published fact or stored-state shape seems wrong.
- The checker demands something this document seems to contradict.
- You are about to add Api surface that no client asked for.
- A change would cost a characteristic the spec names, and no decision yet accepts that trade-off.
- Two contexts in different quanta seem to need a synchronous call.
- A protected unit, port or contract needs a change that removes or alters something. Write `docs/adr/D<N>-title.md` with the requirement, what the current design cannot express, the smallest change that would express it, and the alternatives considered. Then wait. Never work around it in the application or an adapter.

## 9. What the product spec must decide

The spec, or an ADR it links to, decides each of these before code depends on it:

- the implementation language profile(s) (`RUST`, `TYPESCRIPT`, `BLOOD`) per quantum and shell
- the architecture characteristics, in priority order, each with how it is measured and its fitness functions
- the quanta: which contexts deploy together, and whether two versions of a quantum may run at once
- how long a deprecated contract lives before removal
- the bounded contexts, the glossary, and for each context its aggregates and invariants
- for each command, its implementer (aggregate, coordinator or saga), its facts, its rejections and its reply
- for each aggregate, its lifecycle shape, and whether and where it persists
- the Api of each context: its commands, views, queries, streams and published facts, and who each is exposed to
- which policies, sagas and projections react to which facts, and any retained fact log
- the retention of handled idempotency keys, how many tries the relay makes at an outbox item before parking it, and the first backoff between tries
- which external systems need an anti-corruption layer
- whether the product has components (`wit/`, `guests/`), and which of them are pure
- the phases, each with its gate, and the slices in each phase, each with its demo
- the hot paths and their budgets, if any
- the maximum of every collection in state and in the Api, and the page size of every query
- for each driven adapter that leaves the process, its timeout, concurrency limit and circuit breaker; for each driving adapter, its request-size limit
- how deep model checking explores (`foundations/model-bounds.toml`)

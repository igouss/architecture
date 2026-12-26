# Product Spec Template

A product spec lives in `spec/` and says **what** to build and **why**—short enough for an agent to read whole before coding. Skip any section a Tier 0/1 project does not need.

## Rules of Thumb

- **Observable outcomes:** Every requirement names a concrete reply, rejection, query result, or effect—never vague goals like "fast" or "robust".
- **Stories over prose:** If you can't write a concrete *Given / When / Then* story for a requirement, clarify it before coding.
- **Stable hashids (`igouss/hashid` + `igouss/req`):** Author normative requirements, invariants, properties, and decisions in `spec/*.req.md`, mint content-addressed hashids (`req mint`), project `requirements.toon` (`format: 3`), and cite them in tests (`covers: <id>`, `evidence: <claim>`).
- **Separate decided from open:** Agents implement decided items and ask before settling open questions (`Q*`).

## Template (`spec/README.md` + `spec/<area>.req.md`)

`spec/README.md` holds product context, domain boundaries, vertical slices, and open questions:

```markdown
# <Product> — <one-line purpose>
Tier: 0 | 1 | 2 · Language(s): Rust | TypeScript | Blood

## 1. Purpose & Glossary
- **Problem:** <concrete pain>
- **Success:** <observable end-to-end outcome>
- **Terms:** `Term` = exact meaning used in code.

## 2. Domain Model (Tier 1+)
- **Contexts / Aggregates:** name, lifecycle states, invariants (defined in `spec/<area>.req.md`).
- **Commands:** `Command` → `Facts` | `Rejections` | `Reply`.
- **Ports (if any):** interface, operations, typed failure classes (`transient` / `permanent` / `refused`).

## 3. Requirements, Invariants & Properties
Normative items live in `spec/<area>.req.md` and project to `requirements.toon` (`format: 3`) via `igouss/req`.

## 4. Slices
| Slice | Goal | Covers | Demo / Verification | Status |
| --- | --- | --- | --- | --- |
| `S1` | Walking skeleton | `cart-a1b2, cart-c3d4` | `just demo-s1` | `in progress` |

## 5. Decisions, Open Questions & Non-Goals
- `D1` (or `docs/adr/D1-title.md`): Decision + trade-offs.
- `Q1`: Open question + options (do not guess).
- **Non-goals:** Explicitly out of scope for now.
```

## Worked Example (`spec/cart.req.md`)

```markdown
---
prefix: cart
---

## `cart-a1b2` Reject AddItem when cart exceeds 50-item limit
kind: requirement
claim: invariant

### Acceptance

- `cart-a1b2.1` Given a cart with 50 items, when `AddItem { sku: "mug", qty: 1 }`, then rejected `CartFull { max: 50 }` and state is unchanged.

## `cart-c3d4` Cart item count never exceeds 50 across any command sequence
kind: property
claim: invariant

### Acceptance

- `cart-c3d4.1` For any generated command sequence, `cart.items.len() <= 50` and `decide` never emits a fact that `apply` marks `Impossible`.
```

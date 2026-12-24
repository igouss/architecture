# Product Spec Template

A product spec lives in `spec/` and says **what** to build and **why**—short enough for an agent to read whole before coding. Skip any section a Tier 0/1 project does not need.

## Rules of Thumb

- **Observable outcomes:** Every requirement names a concrete reply, rejection, query result, or effect—never vague goals like "fast" or "robust".
- **Stories over prose:** If you can't write a concrete *Given / When / Then* story for a requirement, clarify it before coding.
- **Stable IDs (`REQ-001`, `INV-1`, `P1`, `S1`, `D1`, `Q1`):** Reference them in tests (`covers: REQ-001, P1`) so behavior stays traceable.
- **Separate decided from open:** Agents implement decided items and ask before settling open questions (`Q*`).

## Template (`spec/README.md` or `spec/<area>.md`)

```markdown
# <Product> — <one-line purpose>
Tier: 0 | 1 | 2 · Language(s): Rust | TypeScript | Blood

## 1. Purpose & Glossary
- **Problem:** <concrete pain>
- **Success:** <observable end-to-end outcome>
- **Terms:** `Term` = exact meaning used in code.

## 2. Domain Model (Tier 1+)
- **Contexts / Aggregates:** name, lifecycle states, invariants (`INV-*`).
- **Commands:** `Command` → `Facts` | `Rejections` | `Reply`.
- **Ports (if any):** interface, operations, typed failure classes (`transient` / `permanent` / `refused`).

## 3. Requirements & Stories
`REQ-001` <clear trigger and exact observable outcome>.
- **Story:** Given `<prior commands/state>`, when `<command + actor>`, then `<facts + reply | rejection>`.

## 4. Invariants & Properties
- `INV-1` <statement always true of state>
- `P1` (`invariant` | `round-trip` | `model` | `facts-apply`) covers `REQ-001, INV-1`

## 5. Slices
| Slice | Goal | Covers | Demo / Verification | Status |
| --- | --- | --- | --- | --- |
| `S1` | Walking skeleton | `REQ-001`, `P1` | `just demo-s1` | `in progress` |

## 6. Decisions, Open Questions & Non-Goals
- `D1` (or `docs/adr/D1-title.md`): Decision + trade-offs.
- `Q1`: Open question + options (do not guess).
- **Non-goals:** Explicitly out of scope for now.
```

## Worked Example

```markdown
`CART-001` When `AddItem` exceeds the cart's 50-item limit, reject with `CartFull { max: 50 }`.
- **Story:** Given a cart with 50 items, when `AddItem { sku: "mug", qty: 1 }`, then rejected `CartFull { max: 50 }` and state is unchanged.

`P1` (`invariant`, covers `CART-001, INV-CART-1`): For any generated command sequence, `cart.items.len() <= 50`.
`P2` (`facts-apply`, covers `INV-CART-1`): `decide` never emits a fact that `apply` marks `Impossible`.
```

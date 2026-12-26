# Product Spec Template

A product spec lives in `spec/` and states **what** to build and **why**—high-level, open to implementation choices, and short enough to read whole. Skip any section a Tier 0/1 project does not need.

## Rules of Thumb

- **Observable outcomes:** Name concrete replies, rejections, query results, or effects—never vague goals or implementation details (`F7.9`).
- **Stories over prose:** Every requirement should support a clear *Given / When / Then* behavior check.
- **Stable IDs (`REQ-001`, `INV-1`, `P1`, `S1`, `D1`, `Q1`):** Reference them in tests (`covers: REQ-001, P1`) so behavior stays traceable (`F7.5`, `F7.8`).
- **Separate decided from open:** Implement decided items; never silently settle open questions (`Q*`).

## Template (`spec/README.md` or `spec/<area>.md`)

```markdown
# <Product> — <one-line purpose>
Tier: 0 | 1 | 2 · Language(s): Rust | TypeScript | Blood

## 1. Purpose & Glossary
- **Problem:** <concrete pain>
- **Success:** <observable end-to-end outcome>
- **Terms:** `Term` = domain meaning.

## 2. Domain Model (Tier 1+)
- **Contexts / Aggregates:** lifecycle states and invariants (`INV-*`).
- **Commands:** `Command` → `Facts` | `Rejections` | `Reply`.
- **Ports:** outbound capability boundaries and failure classes (`transient` / `permanent` / `refused`).

## 3. Requirements & Stories
- **`REQ-001`** <trigger and observable outcome>.

## 4. Invariants & Properties
- **`INV-1`** <invariant always true of state>.
- **`P1`** (`invariant` | `round-trip` | `model` | `facts-apply`, covers `REQ-001, INV-1`): <property>.

## 5. Slices
| Slice | Goal | Covers | Verification | Status |
| --- | --- | --- | --- | --- |
| **`S1`** | Walking skeleton | `REQ-001`, `P1` | `just check` | `planned` |

## 6. Decisions, Open Questions & Non-Goals
- `D1` (`docs/adr/D1-title.md`): Decision + trade-offs.
- `Q1`: Open question + options (do not guess).
- **Non-goals:** Explicitly out of scope.
```

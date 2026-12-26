# Product Spec Template

A product spec lives in `spec/` and states **what** to build and **why**—high-level, open to implementation choices, and short enough to read whole. Skip any section a Tier 0/1 project does not need.

## Rules of Thumb

- **Observable outcomes:** Name concrete replies, rejections, query results, or effects—never vague goals or implementation details.
- **Stories over prose:** Every requirement should support a clear *Given / When / Then* behavior check.
- **Semantic, order-free IDs:** Use self-describing handles instead of arbitrary numbers—`req:<area>.<behavior>`, `inv:<area>.<guarantee>`, `prop:<area>.<property>`, `slice:<name>`, `adr:<slug>` (`docs/adr/<slug>.md`), and `q:<topic>`. Reference them in tests (`covers: req:<area>.<behavior>`) so behavior stays traceable. *(For large, multi-agent-minted `.req.md` corpora, use `igouss/req` + `igouss/hashid` with `kind:` / `claim:` attributes projected to `requirements.toon` `format: 3`.)*
- **Separate decided from open:** Implement decided items; never silently settle open questions (`q:*`).

## Template (`spec/README.md` or `spec/<area>.md`)

```markdown
# <Product> — <one-line purpose>
Tier: 0 | 1 | 2 · Language(s): Rust | TypeScript | Blood

## 1. Purpose & Glossary
- **Problem:** <concrete pain>
- **Success:** <observable end-to-end outcome>
- **Terms:** `Term` = domain meaning.

## 2. Domain Model (Tier 1+)
- **Contexts / Aggregates:** lifecycle states and invariants (`inv:*`).
- **Commands:** `Command` → `Facts` | `Rejections` | `Reply`.
- **Ports:** outbound capability boundaries and failure classes (`transient` / `permanent` / `refused`).

## 3. Requirements & Stories
- **`req:<area>.<behavior>`** <trigger and observable outcome>.

## 4. Invariants & Properties
- **`inv:<area>.<guarantee>`** <invariant always true of state>.
- **`prop:<area>.<property>`** (`invariant` | `round-trip` | `model` | `facts-apply`, covers `req:<area>.<behavior>, inv:<area>.<guarantee>`): <property>.

## 5. Slices
| Slice | Goal | Covers | Verification | Status |
| --- | --- | --- | --- | --- |
| **`slice:<name>`** | Walking skeleton | `req:<area>.<behavior>`, `prop:<area>.<property>` | `just check` | `planned` |

## 6. Decisions, Open Questions & Non-Goals
- `adr:<slug>` (`docs/adr/<slug>.md`): Decision + trade-offs.
- `q:<topic>`: Open question + options (do not guess).
- **Non-goals:** Explicitly out of scope.
```

import assert from "node:assert/strict"
import test from "node:test"
import { BoundedArray, BoundedMap, BoundedString } from "../src/bounded.ts"

/** covers: KIT-001 */
test("BoundedString accepts at byte limit and refuses past limit", () => {
  const ok = BoundedString.parse("abcd", 4)
  assert.equal(ok._tag, "Ok")
  if (ok._tag === "Ok") assert.equal(ok.value.value, "abcd")

  const bad = BoundedString.parse("abcde", 4)
  assert.deepEqual(bad, { _tag: "Err", error: { _tag: "LimitExceeded", max: 4, actual: 5 } })

  // Multi-byte UTF-8 counts bytes, not code units
  const utf8Bad = BoundedString.parse("éé", 3)
  assert.deepEqual(utf8Bad, { _tag: "Err", error: { _tag: "LimitExceeded", max: 3, actual: 4 } })
})

/** covers: KIT-002 */
test("BoundedArray accepts at limit and refuses past limit", () => {
  const ok = BoundedArray.parse([1, 2, 3], 3)
  assert.equal(ok._tag, "Ok")
  if (ok._tag === "Ok") assert.equal(ok.value.length, 3)

  const bad = BoundedArray.parse([1, 2, 3, 4], 3)
  assert.deepEqual(bad, { _tag: "Err", error: { _tag: "LimitExceeded", max: 3, actual: 4 } })
})

/** covers: KIT-003 */
test("BoundedMap preserves deterministic sorted key order and enforces limit", () => {
  const ok = BoundedMap.parse([["b", 2], ["a", 1]], 2)
  assert.equal(ok._tag, "Ok")
  if (ok._tag === "Ok") {
    assert.deepEqual(ok.value.entries, [["a", 1], ["b", 2]])
    assert.equal(ok.value.get("a"), 1)
  }

  const bad = BoundedMap.parse([["a", 1], ["b", 2], ["c", 3]], 2)
  assert.deepEqual(bad, { _tag: "Err", error: { _tag: "LimitExceeded", max: 2, actual: 3 } })
})

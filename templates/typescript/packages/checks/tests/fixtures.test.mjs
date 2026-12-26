import assert from "node:assert/strict"
import { spawnSync } from "node:child_process"
import path from "node:path"
import test from "node:test"
import { fileURLToPath } from "node:url"

const HERE = path.dirname(fileURLToPath(import.meta.url))
const CHECK_BIN = path.resolve(HERE, "../src/check.mjs")
const FIXTURES_DIR = path.resolve(HERE, "../../../tests/fixtures/foundations")

/** covers: F7.4 */
test("every foundation fixture fails check.mjs with its expected rule ID", () => {
  for (const rule of ["F1.1", "F1.5", "F2.12", "F3.1", "F3.2", "F3.3", "F4.1", "F5.3", "F7.6", "F7.7"]) {
    const fixtureRoot = path.join(FIXTURES_DIR, rule)
    const res = spawnSync(process.execPath, [CHECK_BIN, fixtureRoot], { encoding: "utf8" })
    assert.notEqual(res.status, 0, `fixture ${rule} unexpectedly passed`)
    assert.ok(res.stderr.includes(rule), `fixture ${rule} stderr did not contain ${rule}: ${res.stderr}`)
  }
})

import assert from "node:assert/strict"
import test from "node:test"
import {
  checkIdempotency,
  evaluateEnvironmentReadiness,
  evaluateEvidenceOutcome,
  isValidSpecId,
  mayJustify,
  type EvidenceOutcomeInput,
} from "../src/attestation.ts"

const sampleVerifiedInput = (): EvidenceOutcomeInput => ({
  status: "verified",
  coverage: "complete",
  sourceValidity: "valid",
  replayCompleteness: "replayable",
  claimedClass: "bounded_model",
  evidenceClass: "proof",
  evidenceLevels: ["E2", "E1"],
  covers: ["INV-1", "REQ-001", "P1"],
  runIdentity: {
    runId: "run-001",
    repo: "igouss/architecture",
    gitRev: "abc1234",
    changeId: "kzvsqwtr",
    nixDrv: "/nix/store/demo.drv",
    commandHash: "sha256:cmd",
    idempotencyKey: "gate:abc1234",
  },
  incompleteCoverageReasons: [],
  absenceOnlyClasses: [],
  passiveReadOnly: false,
})

/** covers: KIT-004 */
test("claim-strength lattice forbids weaker-to-stronger upgrades", () => {
  assert.deepEqual(mayJustify("invariant", "proof"), { _tag: "Ok" })
  assert.deepEqual(mayJustify("proof", "proof"), { _tag: "Ok" })
  assert.deepEqual(mayJustify("benchmark", "invariant"), {
    _tag: "Err",
    error: { _tag: "ClaimLatticeViolation", evidence: "benchmark", claimed: "invariant" },
  })
  assert.deepEqual(mayJustify("statistical", "proof"), {
    _tag: "Err",
    error: { _tag: "ClaimLatticeViolation", evidence: "statistical", claimed: "proof" },
  })
})

/** covers: KIT-005 */
test("evaluateEvidenceOutcome derives verified strictly and fails closed", () => {
  const valid = evaluateEvidenceOutcome(sampleVerifiedInput())
  assert.equal(valid._tag, "Ok")
  if (valid._tag === "Ok") {
    assert.equal(valid.value.verified, true)
    assert.deepEqual(valid.value.covers, ["INV-1", "P1", "REQ-001"])
    assert.deepEqual(valid.value.evidenceLevels, ["E1", "E2"])
  }

  const stale = evaluateEvidenceOutcome({ ...sampleVerifiedInput(), sourceValidity: "stale" })
  assert.equal(stale._tag, "Ok")
  if (stale._tag === "Ok") assert.equal(stale.value.verified, false)

  const contradictory = evaluateEvidenceOutcome({
    ...sampleVerifiedInput(),
    incompleteCoverageReasons: ["skipped_live_e2e"],
  })
  assert.deepEqual(contradictory, {
    _tag: "Err",
    error: { _tag: "CompleteCoverageWithIncompleteReasons" },
  })

  const fakeReplay = evaluateEvidenceOutcome({
    ...sampleVerifiedInput(),
    absenceOnlyClasses: ["external_api_secret"],
  })
  assert.deepEqual(fakeReplay, {
    _tag: "Err",
    error: { _tag: "ReplayableWithAbsenceOnlyClasses" },
  })

  const badId = evaluateEvidenceOutcome({ ...sampleVerifiedInput(), covers: ["bad-id"] })
  assert.deepEqual(badId, { _tag: "Err", error: { _tag: "InvalidSpecId", specId: "bad-id" } })
  assert.equal(isValidSpecId("WSP-002"), true)
  assert.equal(isValidSpecId("INV-WSP-1"), true)
  assert.equal(isValidSpecId("D10"), true)
  assert.equal(isValidSpecId("req-1"), false)
})

/** covers: KIT-006 */
test("checkIdempotency and evaluateEnvironmentReadiness fail closed", () => {
  assert.deepEqual(checkIdempotency(undefined, "h1"), { _tag: "RecordNew" })
  assert.deepEqual(checkIdempotency("h1", "h1"), { _tag: "AlreadyRecorded" })
  assert.deepEqual(checkIdempotency("h1", "h2"), {
    _tag: "Conflict",
    existingHash: "h1",
    incomingHash: "h2",
  })

  const entries = [
    { source: "git", authority: "authoritative" as const, detail: "clean HEAD" },
    { source: "beads", authority: "stale" as const, detail: "jsonl ahead", recoveryAction: "br sync" },
  ]
  const blocked = evaluateEnvironmentReadiness(entries, ["git", "beads"])
  assert.equal(blocked.ready, false)
  assert.deepEqual(blocked.blockingSources, ["beads"])
  assert.deepEqual(blocked.degradedSources, ["beads"])

  const ready = evaluateEnvironmentReadiness(entries, ["git"])
  assert.equal(ready.ready, true)
  assert.deepEqual(ready.blockingSources, [])
})

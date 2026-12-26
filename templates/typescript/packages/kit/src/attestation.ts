export const EVIDENCE_OUTCOME_SCHEMA = "igouss.evidence_outcome.v1" as const
export const ENVIRONMENT_ATTESTATION_SCHEMA = "igouss.environment_attestation.v1" as const

export const CLAIM_CLASSES = [
  "benchmark",
  "slo",
  "statistical",
  "bounded_model",
  "proof",
  "invariant",
] as const

export type ClaimClass = (typeof CLAIM_CLASSES)[number]

const CLAIM_RANK: Readonly<Record<ClaimClass, number>> = {
  benchmark: 1,
  slo: 2,
  statistical: 3,
  bounded_model: 4,
  proof: 5,
  invariant: 6,
}

export interface ClaimLatticeViolation {
  readonly _tag: "ClaimLatticeViolation"
  readonly evidence: ClaimClass
  readonly claimed: ClaimClass
}

export type ClaimCheckResult =
  | { readonly _tag: "Ok" }
  | { readonly _tag: "Err"; readonly error: ClaimLatticeViolation }

export const claimRank = (cls: ClaimClass): number => CLAIM_RANK[cls]

export const parseClaimClass = (raw: string): ClaimClass | undefined => {
  switch (raw) {
    case "benchmark":
    case "slo":
    case "statistical":
    case "bounded_model":
    case "proof":
    case "invariant":
      return raw
    default:
      return undefined
  }
}

export const mayJustify = (evidence: ClaimClass, claimed: ClaimClass): ClaimCheckResult =>
  claimRank(evidence) >= claimRank(claimed)
    ? { _tag: "Ok" }
    : { _tag: "Err", error: { _tag: "ClaimLatticeViolation", evidence, claimed } }

export const EVIDENCE_LEVELS = ["E0", "E1", "E2", "E3", "E4", "E5", "E6"] as const
export type EvidenceLevel = (typeof EVIDENCE_LEVELS)[number]

export const REPLAY_COMPLETENESS = [
  "replayable",
  "structural_replay",
  "verifiable_with_artifacts",
  "audit_only",
] as const
export type ReplayCompleteness = (typeof REPLAY_COMPLETENESS)[number]

export const EVIDENCE_STATUSES = [
  "verified",
  "observed",
  "empty",
  "missing_store",
  "not_found",
  "abstained",
  "conflicting",
  "already_recorded",
  "stale_source",
  "failed",
  "in_flight",
  "unknown",
] as const
export type EvidenceStatus = (typeof EVIDENCE_STATUSES)[number]

export const COVERAGE_KINDS = ["complete", "incomplete", "unknown"] as const
export type CoverageKind = (typeof COVERAGE_KINDS)[number]

export const SOURCE_VALIDITIES = [
  "valid",
  "missing_anchor",
  "stale",
  "invalid",
  "not_applicable",
  "unknown",
] as const
export type SourceValidity = (typeof SOURCE_VALIDITIES)[number]

export interface RunIdentity {
  readonly runId: string
  readonly repo: string
  readonly gitRev: string
  readonly changeId?: string
  readonly nixDrv?: string
  readonly commandHash: string
  readonly idempotencyKey: string
}

export interface EvidenceOutcomeInput {
  readonly status: EvidenceStatus
  readonly coverage: CoverageKind
  readonly sourceValidity: SourceValidity
  readonly replayCompleteness: ReplayCompleteness
  readonly claimedClass: ClaimClass
  readonly evidenceClass: ClaimClass
  readonly evidenceLevels: ReadonlyArray<EvidenceLevel>
  readonly covers: ReadonlyArray<string>
  readonly runIdentity: RunIdentity
  readonly incompleteCoverageReasons: ReadonlyArray<string>
  readonly absenceOnlyClasses: ReadonlyArray<string>
  readonly passiveReadOnly: boolean
}

export type EvidenceViolation =
  | { readonly _tag: "EmptyRunId" }
  | { readonly _tag: "EmptyRepo" }
  | { readonly _tag: "EmptyGitRev" }
  | { readonly _tag: "EmptyIdempotencyKey" }
  | { readonly _tag: "InvalidSpecId"; readonly specId: string }
  | { readonly _tag: "ClaimUpgradeForbidden"; readonly violation: ClaimLatticeViolation }
  | { readonly _tag: "CompleteCoverageWithIncompleteReasons" }
  | { readonly _tag: "ReplayableWithAbsenceOnlyClasses" }

export interface TypedEvidenceOutcome {
  readonly schema: typeof EVIDENCE_OUTCOME_SCHEMA
  readonly status: EvidenceStatus
  readonly coverage: CoverageKind
  readonly sourceValidity: SourceValidity
  readonly replayCompleteness: ReplayCompleteness
  readonly claimedClass: ClaimClass
  readonly evidenceClass: ClaimClass
  readonly evidenceLevels: ReadonlyArray<EvidenceLevel>
  readonly covers: ReadonlyArray<string>
  readonly runIdentity: RunIdentity
  readonly incompleteCoverageReasons: ReadonlyArray<string>
  readonly absenceOnlyClasses: ReadonlyArray<string>
  readonly passiveReadOnly: boolean
  readonly verified: boolean
}

export type EvidenceOutcomeResult =
  | { readonly _tag: "Ok"; readonly value: TypedEvidenceOutcome }
  | { readonly _tag: "Err"; readonly error: EvidenceViolation }

const isAsciiUpper = (code: number): boolean => code >= 65 && code <= 90
const isAsciiDigit = (code: number): boolean => code >= 48 && code <= 57

export const isValidSpecId = (id: string): boolean => {
  if (id.length < 2) return false
  const first = id.charCodeAt(0)
  if (!isAsciiUpper(first)) return false

  // Short form: P1, S12, D10
  if (first === 80 || first === 83 || first === 68) {
    let allDigits = true
    for (let i = 1; i < id.length; i += 1) {
      if (!isAsciiDigit(id.charCodeAt(i))) {
        allDigits = false
        break
      }
    }
    if (allDigits) return true
  }

  // Prefixed form: REQ-001, INV-1, INV-WSP-1, WSP-002
  const parts = id.split("-")
  if (parts.length < 2) return false
  const prefix = parts[0]
  if (prefix === undefined || prefix.length < 2) return false
  for (let i = 0; i < prefix.length; i += 1) {
    if (!isAsciiUpper(prefix.charCodeAt(i))) return false
  }
  for (let p = 1; p < parts.length; p += 1) {
    const part = parts[p]
    if (part === undefined || part.length === 0) return false
    for (let i = 0; i < part.length; i += 1) {
      const c = part.charCodeAt(i)
      if (!isAsciiUpper(c) && !isAsciiDigit(c)) return false
    }
  }
  return true
}

const compareStrings = (a: string, b: string): number => (a < b ? -1 : a > b ? 1 : 0)

export const evaluateEvidenceOutcome = (input: EvidenceOutcomeInput): EvidenceOutcomeResult => {
  if (input.runIdentity.runId.trim().length === 0) {
    return { _tag: "Err", error: { _tag: "EmptyRunId" } }
  }
  if (input.runIdentity.repo.trim().length === 0) {
    return { _tag: "Err", error: { _tag: "EmptyRepo" } }
  }
  if (input.runIdentity.gitRev.trim().length === 0) {
    return { _tag: "Err", error: { _tag: "EmptyGitRev" } }
  }
  if (input.runIdentity.idempotencyKey.trim().length === 0) {
    return { _tag: "Err", error: { _tag: "EmptyIdempotencyKey" } }
  }

  const lattice = mayJustify(input.evidenceClass, input.claimedClass)
  if (lattice._tag === "Err") {
    return { _tag: "Err", error: { _tag: "ClaimUpgradeForbidden", violation: lattice.error } }
  }

  if (input.coverage === "complete" && input.incompleteCoverageReasons.length > 0) {
    return { _tag: "Err", error: { _tag: "CompleteCoverageWithIncompleteReasons" } }
  }

  if (input.replayCompleteness === "replayable" && input.absenceOnlyClasses.length > 0) {
    return { _tag: "Err", error: { _tag: "ReplayableWithAbsenceOnlyClasses" } }
  }

  const uniqueCovers = new Set<string>()
  for (const specId of input.covers) {
    if (!isValidSpecId(specId)) {
      return { _tag: "Err", error: { _tag: "InvalidSpecId", specId } }
    }
    uniqueCovers.add(specId)
  }

  const uniqueLevels = new Set<EvidenceLevel>(input.evidenceLevels)
  const verified =
    input.status === "verified" &&
    input.coverage === "complete" &&
    input.sourceValidity === "valid" &&
    input.incompleteCoverageReasons.length === 0

  return {
    _tag: "Ok",
    value: {
      schema: EVIDENCE_OUTCOME_SCHEMA,
      status: input.status,
      coverage: input.coverage,
      sourceValidity: input.sourceValidity,
      replayCompleteness: input.replayCompleteness,
      claimedClass: input.claimedClass,
      evidenceClass: input.evidenceClass,
      evidenceLevels: [...uniqueLevels].sort(compareStrings),
      covers: [...uniqueCovers].sort(compareStrings),
      runIdentity: input.runIdentity,
      incompleteCoverageReasons: [...input.incompleteCoverageReasons],
      absenceOnlyClasses: [...input.absenceOnlyClasses],
      passiveReadOnly: input.passiveReadOnly,
      verified,
    },
  }
}

export type IdempotencyDecision =
  | { readonly _tag: "RecordNew" }
  | { readonly _tag: "AlreadyRecorded" }
  | { readonly _tag: "Conflict"; readonly existingHash: string; readonly incomingHash: string }

export const checkIdempotency = (
  existingHash: string | undefined,
  incomingHash: string,
): IdempotencyDecision => {
  if (existingHash === undefined) return { _tag: "RecordNew" }
  if (existingHash === incomingHash) return { _tag: "AlreadyRecorded" }
  return { _tag: "Conflict", existingHash, incomingHash }
}

export const AUTHORITY_LEVELS = [
  "authoritative",
  "advisory",
  "degraded",
  "stale",
  "unavailable",
  "contradicted",
] as const
export type AuthorityLevel = (typeof AUTHORITY_LEVELS)[number]

export interface SourceAuthorityEntry {
  readonly source: string
  readonly authority: AuthorityLevel
  readonly detail: string
  readonly recoveryAction?: string
}

export interface EnvironmentReadiness {
  readonly schema: typeof ENVIRONMENT_ATTESTATION_SCHEMA
  readonly ready: boolean
  readonly blockingSources: ReadonlyArray<string>
  readonly degradedSources: ReadonlyArray<string>
  readonly contradictedSources: ReadonlyArray<string>
  readonly entries: ReadonlyArray<SourceAuthorityEntry>
}

export const evaluateEnvironmentReadiness = (
  entries: ReadonlyArray<SourceAuthorityEntry>,
  requiredSources: ReadonlyArray<string>,
): EnvironmentReadiness => {
  const blocking = new Set<string>()
  const degraded = new Set<string>()
  const contradicted = new Set<string>()

  for (const entry of entries) {
    if (entry.authority === "degraded" || entry.authority === "stale" || entry.authority === "unavailable") {
      degraded.add(entry.source)
    } else if (entry.authority === "contradicted") {
      contradicted.add(entry.source)
      blocking.add(entry.source)
    }
  }

  for (const required of requiredSources) {
    const found = entries.find((entry) => entry.source === required)
    if (found === undefined || found.authority !== "authoritative") {
      blocking.add(required)
    }
  }

  return {
    schema: ENVIRONMENT_ATTESTATION_SCHEMA,
    ready: blocking.size === 0 && contradicted.size === 0,
    blockingSources: [...blocking].sort(compareStrings),
    degradedSources: [...degraded].sort(compareStrings),
    contradictedSources: [...contradicted].sort(compareStrings),
    entries: [...entries],
  }
}

use alloc::collections::BTreeSet;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// Schema version for serialized typed evidence outcomes.
pub const EVIDENCE_OUTCOME_SCHEMA: &str = "igouss.evidence_outcome.v1";

/// Schema version for read-only pre-flight environment attestations.
pub const ENVIRONMENT_ATTESTATION_SCHEMA: &str = "igouss.environment_attestation.v1";

/// Ordered epistemic claim-strength lattice (`invariant > proof > bounded_model > statistical > slo > benchmark`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ClaimClass {
    Benchmark,
    Slo,
    Statistical,
    BoundedModel,
    Proof,
    Invariant,
}

impl ClaimClass {
    pub const fn rank(self) -> u8 {
        match self {
            Self::Benchmark => 1,
            Self::Slo => 2,
            Self::Statistical => 3,
            Self::BoundedModel => 4,
            Self::Proof => 5,
            Self::Invariant => 6,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Benchmark => "benchmark",
            Self::Slo => "slo",
            Self::Statistical => "statistical",
            Self::BoundedModel => "bounded_model",
            Self::Proof => "proof",
            Self::Invariant => "invariant",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "benchmark" => Some(Self::Benchmark),
            "slo" => Some(Self::Slo),
            "statistical" => Some(Self::Statistical),
            "bounded_model" => Some(Self::BoundedModel),
            "proof" => Some(Self::Proof),
            "invariant" => Some(Self::Invariant),
            _ => None,
        }
    }
}

/// Weaker evidence attempting to justify a stronger claim fails closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClaimLatticeViolation {
    pub evidence: ClaimClass,
    pub claimed: ClaimClass,
}

pub const fn may_justify(
    evidence: ClaimClass,
    claimed: ClaimClass,
) -> Result<(), ClaimLatticeViolation> {
    if evidence.rank() >= claimed.rank() {
        Ok(())
    } else {
        Err(ClaimLatticeViolation { evidence, claimed })
    }
}

/// Multi-dimensional evidence vector classes (`E0`..`E6`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EvidenceLevel {
    E0Constitution,
    E1LocalExact,
    E2ReferenceModel,
    E3Differential,
    E4FaultAdversarial,
    E5Performance,
    E6OperationalSlo,
}

/// Honest replay classification for an evidence pack.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplayCompleteness {
    Replayable,
    StructuralReplay,
    VerifiableWithArtifacts,
    AuditOnly,
}

/// Process-exit-code-independent typed outcome status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvidenceStatus {
    Verified,
    Observed,
    Empty,
    MissingStore,
    NotFound,
    Abstained,
    Conflicting,
    AlreadyRecorded,
    StaleSource,
    Failed,
    InFlight,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoverageKind {
    Complete,
    Incomplete,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceValidity {
    Valid,
    MissingAnchor,
    Stale,
    Invalid,
    NotApplicable,
    Unknown,
}

/// Stable provenance identity binding an execution or verification run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunIdentity {
    pub run_id: String,
    pub repo: String,
    pub git_rev: String,
    pub change_id: Option<String>,
    pub nix_drv: Option<String>,
    pub command_hash: String,
    pub idempotency_key: String,
}

/// Unvalidated caller input for constructing a [`TypedEvidenceOutcome`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvidenceOutcomeInput {
    pub status: EvidenceStatus,
    pub coverage: CoverageKind,
    pub source_validity: SourceValidity,
    pub replay_completeness: ReplayCompleteness,
    pub claimed_class: ClaimClass,
    pub evidence_class: ClaimClass,
    pub evidence_levels: Vec<EvidenceLevel>,
    pub covers: Vec<String>,
    pub run_identity: RunIdentity,
    pub incomplete_coverage_reasons: Vec<String>,
    pub absence_only_classes: Vec<String>,
    pub passive_read_only: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvidenceViolation {
    EmptyRunId,
    EmptyRepo,
    EmptyGitRev,
    EmptyIdempotencyKey,
    InvalidSpecId(String),
    ClaimUpgradeForbidden(ClaimLatticeViolation),
    CompleteCoverageWithIncompleteReasons,
    ReplayableWithAbsenceOnlyClasses,
}

/// Validated epistemic outcome whose `verified` flag is derived strictly from invariants.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedEvidenceOutcome {
    pub status: EvidenceStatus,
    pub coverage: CoverageKind,
    pub source_validity: SourceValidity,
    pub replay_completeness: ReplayCompleteness,
    pub claimed_class: ClaimClass,
    pub evidence_class: ClaimClass,
    pub evidence_levels: Vec<EvidenceLevel>,
    pub covers: Vec<String>,
    pub run_identity: RunIdentity,
    pub incomplete_coverage_reasons: Vec<String>,
    pub absence_only_classes: Vec<String>,
    pub passive_read_only: bool,
    verified: bool,
}

impl TypedEvidenceOutcome {
    pub const fn is_verified(&self) -> bool {
        self.verified
    }
}

fn is_ascii_upper_or_digit(byte: u8) -> bool {
    byte.is_ascii_uppercase() || byte.is_ascii_digit()
}

/// Validates stable spec IDs: `<PREFIX>-<NUM|TOKEN>` (e.g. `REQ-001`, `INV-WSP-1`, `KIT-001`) or `P<N>`, `S<N>`, `D<N>`.
pub fn is_valid_spec_id(id: &str) -> bool {
    let bytes = id.as_bytes();
    let Some(first) = bytes.first().copied() else {
        return false;
    };
    if !first.is_ascii_uppercase() {
        return false;
    }

    // Short form: P1, S12, D9
    if matches!(first, b'P' | b'S' | b'D')
        && bytes.len() >= 2
        && bytes.iter().skip(1).all(|b| b.is_ascii_digit())
    {
        return true;
    }

    // Prefixed form: REQ-001, INV-1, INV-WSP-1, WSP-002
    let mut parts = id.split('-');
    let Some(prefix) = parts.next() else {
        return false;
    };
    if prefix.len() < 2 || !prefix.bytes().all(|b| b.is_ascii_uppercase()) {
        return false;
    }
    let mut count = 0_usize;
    for part in parts {
        if part.is_empty() || !part.bytes().all(is_ascii_upper_or_digit) {
            return false;
        }
        count = count.saturating_add(1);
    }
    count >= 1
}

/// Pure smart constructor that enforces fail-closed epistemic invariants and derives `verified`.
pub fn evaluate_evidence_outcome(
    input: EvidenceOutcomeInput,
) -> Result<TypedEvidenceOutcome, EvidenceViolation> {
    if input.run_identity.run_id.trim().is_empty() {
        return Err(EvidenceViolation::EmptyRunId);
    }
    if input.run_identity.repo.trim().is_empty() {
        return Err(EvidenceViolation::EmptyRepo);
    }
    if input.run_identity.git_rev.trim().is_empty() {
        return Err(EvidenceViolation::EmptyGitRev);
    }
    if input.run_identity.idempotency_key.trim().is_empty() {
        return Err(EvidenceViolation::EmptyIdempotencyKey);
    }
    if let Err(v) = may_justify(input.evidence_class, input.claimed_class) {
        return Err(EvidenceViolation::ClaimUpgradeForbidden(v));
    }
    if input.coverage == CoverageKind::Complete && !input.incomplete_coverage_reasons.is_empty() {
        return Err(EvidenceViolation::CompleteCoverageWithIncompleteReasons);
    }
    if input.replay_completeness == ReplayCompleteness::Replayable
        && !input.absence_only_classes.is_empty()
    {
        return Err(EvidenceViolation::ReplayableWithAbsenceOnlyClasses);
    }

    let mut unique_covers = BTreeSet::new();
    for spec_id in &input.covers {
        if !is_valid_spec_id(spec_id) {
            return Err(EvidenceViolation::InvalidSpecId(spec_id.clone()));
        }
        unique_covers.insert(spec_id.clone());
    }

    let mut unique_levels = BTreeSet::new();
    for level in input.evidence_levels {
        unique_levels.insert(level);
    }

    let verified = matches!(input.status, EvidenceStatus::Verified)
        && matches!(input.coverage, CoverageKind::Complete)
        && matches!(input.source_validity, SourceValidity::Valid)
        && input.incomplete_coverage_reasons.is_empty();

    Ok(TypedEvidenceOutcome {
        status: input.status,
        coverage: input.coverage,
        source_validity: input.source_validity,
        replay_completeness: input.replay_completeness,
        claimed_class: input.claimed_class,
        evidence_class: input.evidence_class,
        evidence_levels: unique_levels.into_iter().collect(),
        covers: unique_covers.into_iter().collect(),
        run_identity: input.run_identity,
        incomplete_coverage_reasons: input.incomplete_coverage_reasons,
        absence_only_classes: input.absence_only_classes,
        passive_read_only: input.passive_read_only,
        verified,
    })
}

/// Fail-closed idempotency check for agent writes (issues, ledger records, memory entries).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdempotencyDecision {
    RecordNew,
    AlreadyRecorded,
    Conflict {
        existing_hash: String,
        incoming_hash: String,
    },
}

pub fn check_idempotency(existing_hash: Option<&str>, incoming_hash: &str) -> IdempotencyDecision {
    match existing_hash {
        None => IdempotencyDecision::RecordNew,
        Some(prev) if prev == incoming_hash => IdempotencyDecision::AlreadyRecorded,
        Some(prev) => IdempotencyDecision::Conflict {
            existing_hash: prev.to_string(),
            incoming_hash: incoming_hash.to_string(),
        },
    }
}

/// Pre-flight source authority posture for read-only environment attestation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthorityLevel {
    Authoritative,
    Advisory,
    Degraded,
    Stale,
    Unavailable,
    Contradicted,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceAuthorityEntry {
    pub source: String,
    pub authority: AuthorityLevel,
    pub detail: String,
    pub recovery_action: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvironmentReadiness {
    pub ready: bool,
    pub blocking_sources: Vec<String>,
    pub degraded_sources: Vec<String>,
    pub contradicted_sources: Vec<String>,
}

/// Evaluates whether an agent may act on the current environment snapshot.
pub fn evaluate_environment_readiness(
    entries: &[SourceAuthorityEntry],
    required_sources: &[&str],
) -> EnvironmentReadiness {
    let mut blocking = BTreeSet::new();
    let mut degraded = BTreeSet::new();
    let mut contradicted = BTreeSet::new();

    for entry in entries {
        match entry.authority {
            AuthorityLevel::Authoritative | AuthorityLevel::Advisory => {}
            AuthorityLevel::Degraded | AuthorityLevel::Stale => {
                degraded.insert(entry.source.clone());
            }
            AuthorityLevel::Unavailable => {
                degraded.insert(entry.source.clone());
            }
            AuthorityLevel::Contradicted => {
                contradicted.insert(entry.source.clone());
                blocking.insert(entry.source.clone());
            }
        }
    }

    for &required in required_sources {
        let found = entries.iter().find(|e| e.source == required);
        match found {
            Some(entry) if matches!(entry.authority, AuthorityLevel::Authoritative) => {}
            Some(_) | None => {
                blocking.insert(required.to_string());
            }
        }
    }

    let ready = blocking.is_empty() && contradicted.is_empty();
    EnvironmentReadiness {
        ready,
        blocking_sources: blocking.into_iter().collect(),
        degraded_sources: degraded.into_iter().collect(),
        contradicted_sources: contradicted.into_iter().collect(),
    }
}

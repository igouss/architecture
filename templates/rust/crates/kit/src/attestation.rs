use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// Schema version for serialized typed evidence outcomes.
pub const EVIDENCE_OUTCOME_SCHEMA: &str = "igouss.evidence_outcome.v1";

/// Schema version for read-only pre-flight environment attestations.
pub const ENVIRONMENT_ATTESTATION_SCHEMA: &str = "igouss.environment_attestation.v1";

/// Expected TOON projection format emitted by `igouss/req`.
pub const REQ_TOON_FORMAT: u32 = 3;

/// Parsed `igouss/hashid` identifier obeying `GR-1`..`GR-7`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedHashId {
    pub prefix: String,
    pub hash: String,
    pub child_path: Vec<u32>,
    pub canonical: String,
}

fn is_prefix_byte(byte: u8) -> bool {
    byte.is_ascii_lowercase()
        || byte.is_ascii_digit()
        || matches!(byte, b'_' | b'-' | b'.' | b':' | b'#')
}

fn is_base36_byte(byte: u8) -> bool {
    byte.is_ascii_lowercase() || byte.is_ascii_digit()
}

/// Strictly parses an `igouss/hashid` (`prefix "-" hash [ "." segment *( "." segment ) ]`).
/// Splits on the **last** `-` (`GR-2`) and canonicalizes child segments without leading zeros (`GR-6`).
pub fn parse_hashid(raw: &str) -> Option<ParsedHashId> {
    let (prefix, rest) = raw.rsplit_once('-')?;
    if prefix.is_empty() || prefix.len() > 64 || !prefix.bytes().all(is_prefix_byte) {
        return None;
    }

    let (hash, child_raw) = match rest.split_once('.') {
        Some((h, tail)) => (h, Some(tail)),
        None => (rest, None),
    };
    if hash.is_empty() || hash.len() > 40 || !hash.bytes().all(is_base36_byte) {
        return None;
    }

    let mut child_path = Vec::new();
    if let Some(tail) = child_raw {
        for seg in tail.split('.') {
            if seg.is_empty() || seg.len() > 10 || !seg.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            let num: u32 = seg.parse().ok()?;
            child_path.push(num);
        }
    }

    let mut canonical = format!("{prefix}-{hash}");
    for seg in &child_path {
        canonical.push('.');
        canonical.push_str(&seg.to_string());
    }

    Some(ParsedHashId {
        prefix: prefix.to_string(),
        hash: hash.to_string(),
        child_path,
        canonical,
    })
}

/// Returns `true` iff `raw` satisfies `igouss/hashid` grammar (`GR-1`..`GR-7`).
pub fn is_valid_hashid(raw: &str) -> bool {
    parse_hashid(raw).is_some()
}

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
    /// Content-addressed `hashid` for this run (e.g. `run-gate-3f9k`).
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
    /// Covered `igouss/hashid` addresses from `requirements.toon`.
    pub covers: Vec<String>,
    pub run_identity: RunIdentity,
    pub incomplete_coverage_reasons: Vec<String>,
    pub absence_only_classes: Vec<String>,
    pub passive_read_only: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvidenceViolation {
    InvalidRunId(String),
    EmptyRepo,
    EmptyGitRev,
    EmptyIdempotencyKey,
    InvalidHashId(String),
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

/// Pure smart constructor that enforces fail-closed epistemic invariants and derives `verified`.
pub fn evaluate_evidence_outcome(
    mut input: EvidenceOutcomeInput,
) -> Result<TypedEvidenceOutcome, EvidenceViolation> {
    let Some(parsed_run_id) = parse_hashid(&input.run_identity.run_id) else {
        return Err(EvidenceViolation::InvalidRunId(input.run_identity.run_id));
    };
    input.run_identity.run_id = parsed_run_id.canonical;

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
    for raw_id in &input.covers {
        let Some(parsed) = parse_hashid(raw_id) else {
            return Err(EvidenceViolation::InvalidHashId(raw_id.clone()));
        };
        unique_covers.insert(parsed.canonical);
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
            AuthorityLevel::Degraded | AuthorityLevel::Stale | AuthorityLevel::Unavailable => {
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

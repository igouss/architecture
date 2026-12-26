use kit::{
    AuthorityLevel, ClaimClass, ClaimLatticeViolation, CoverageKind, EvidenceLevel,
    EvidenceOutcomeInput, EvidenceStatus, EvidenceViolation, IdempotencyDecision,
    ReplayCompleteness, RunIdentity, SourceAuthorityEntry, SourceValidity, check_idempotency,
    evaluate_environment_readiness, evaluate_evidence_outcome, is_valid_spec_id, may_justify,
};

fn sample_identity() -> RunIdentity {
    RunIdentity {
        run_id: "run-001".to_owned(),
        repo: "igouss/architecture".to_owned(),
        git_rev: "abc1234".to_owned(),
        change_id: Some("kzvsqwtr".to_owned()),
        nix_drv: Some("/nix/store/demo.drv".to_owned()),
        command_hash: "sha256:cmd".to_owned(),
        idempotency_key: "gate:abc1234".to_owned(),
    }
}

fn sample_verified_input() -> EvidenceOutcomeInput {
    EvidenceOutcomeInput {
        status: EvidenceStatus::Verified,
        coverage: CoverageKind::Complete,
        source_validity: SourceValidity::Valid,
        replay_completeness: ReplayCompleteness::Replayable,
        claimed_class: ClaimClass::BoundedModel,
        evidence_class: ClaimClass::Proof,
        evidence_levels: vec![EvidenceLevel::E1LocalExact, EvidenceLevel::E2ReferenceModel],
        covers: vec!["INV-1".to_owned(), "REQ-001".to_owned(), "P1".to_owned()],
        run_identity: sample_identity(),
        incomplete_coverage_reasons: Vec::new(),
        absence_only_classes: Vec::new(),
        passive_read_only: false,
    }
}

/// covers: KIT-004
#[test]
fn claim_strength_lattice_forbids_weaker_to_stronger_upgrades() {
    assert_eq!(may_justify(ClaimClass::Invariant, ClaimClass::Proof), Ok(()));
    assert_eq!(may_justify(ClaimClass::Proof, ClaimClass::Proof), Ok(()));
    assert_eq!(
        may_justify(ClaimClass::Benchmark, ClaimClass::Invariant),
        Err(ClaimLatticeViolation {
            evidence: ClaimClass::Benchmark,
            claimed: ClaimClass::Invariant,
        })
    );
    assert_eq!(
        may_justify(ClaimClass::Statistical, ClaimClass::Proof),
        Err(ClaimLatticeViolation {
            evidence: ClaimClass::Statistical,
            claimed: ClaimClass::Proof,
        })
    );
}

/// covers: KIT-005
#[test]
fn evidence_outcome_derives_verified_strictly_and_fails_closed() {
    let valid = evaluate_evidence_outcome(sample_verified_input()).expect("valid outcome");
    assert!(valid.is_verified());
    assert_eq!(valid.covers, vec!["INV-1", "P1", "REQ-001"]);

    // Stale source forces verified = false even if status claims Verified
    let mut stale = sample_verified_input();
    stale.source_validity = SourceValidity::Stale;
    let stale_outcome = evaluate_evidence_outcome(stale).expect("stale outcome evaluates");
    assert!(!stale_outcome.is_verified());

    // Complete coverage with non-empty incomplete reasons is rejected
    let mut contradictory = sample_verified_input();
    contradictory.incomplete_coverage_reasons = vec!["skipped_live_e2e".to_owned()];
    assert_eq!(
        evaluate_evidence_outcome(contradictory),
        Err(EvidenceViolation::CompleteCoverageWithIncompleteReasons)
    );

    // Replayable with absence-only classes (e.g. secrets/third-party calls) is rejected
    let mut fake_replay = sample_verified_input();
    fake_replay.absence_only_classes = vec!["external_api_secret".to_owned()];
    assert_eq!(
        evaluate_evidence_outcome(fake_replay),
        Err(EvidenceViolation::ReplayableWithAbsenceOnlyClasses)
    );

    // Invalid spec ID is rejected
    let mut bad_id = sample_verified_input();
    bad_id.covers = vec!["not-a-spec-id".to_owned()];
    assert_eq!(
        evaluate_evidence_outcome(bad_id),
        Err(EvidenceViolation::InvalidSpecId("not-a-spec-id".to_owned()))
    );
    assert!(is_valid_spec_id("WSP-002"));
    assert!(is_valid_spec_id("INV-WSP-1"));
    assert!(is_valid_spec_id("D10"));
    assert!(!is_valid_spec_id("req-1"));
}

/// covers: KIT-006
#[test]
fn idempotency_and_source_authority_fail_closed() {
    assert_eq!(check_idempotency(None, "h1"), IdempotencyDecision::RecordNew);
    assert_eq!(
        check_idempotency(Some("h1"), "h1"),
        IdempotencyDecision::AlreadyRecorded
    );
    assert_eq!(
        check_idempotency(Some("h1"), "h2"),
        IdempotencyDecision::Conflict {
            existing_hash: "h1".to_owned(),
            incoming_hash: "h2".to_owned(),
        }
    );

    let entries = vec![
        SourceAuthorityEntry {
            source: "git".to_owned(),
            authority: AuthorityLevel::Authoritative,
            detail: "clean HEAD".to_owned(),
            recovery_action: None,
        },
        SourceAuthorityEntry {
            source: "beads".to_owned(),
            authority: AuthorityLevel::Stale,
            detail: "jsonl ahead of sqlite".to_owned(),
            recovery_action: Some("br sync".to_owned()),
        },
    ];
    let blocked = evaluate_environment_readiness(&entries, &["git", "beads"]);
    assert!(!blocked.ready);
    assert_eq!(blocked.blocking_sources, vec!["beads"]);
    assert_eq!(blocked.degraded_sources, vec!["beads"]);

    let ok = evaluate_environment_readiness(&entries, &["git"]);
    assert!(ok.ready);
    assert!(ok.blocking_sources.is_empty());
}

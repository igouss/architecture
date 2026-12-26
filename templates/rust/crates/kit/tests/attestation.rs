use kit::attestation::{
    AuthorityLevel, ClaimClass, ClaimLatticeViolation, CoverageKind, EvidenceLevel,
    EvidenceOutcomeInput, EvidenceStatus, EvidenceViolation, IdempotencyDecision,
    ReplayCompleteness, RunIdentity, SourceAuthorityEntry, SourceValidity, check_idempotency,
    evaluate_environment_readiness, evaluate_evidence_outcome, is_valid_hashid, may_justify,
    parse_hashid,
};

fn sample_identity() -> RunIdentity {
    RunIdentity {
        run_id: "run-gate-3f9k".to_owned(),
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
        covers: vec![
            "req-order-8cda.01".to_owned(),
            "inv-kit-3f9k".to_owned(),
            "req-order-8cda".to_owned(),
        ],
        run_identity: sample_identity(),
        incomplete_coverage_reasons: Vec::new(),
        absence_only_classes: Vec::new(),
        passive_read_only: false,
    }
}

/// covers: kit-attest-8cda
#[test]
fn hashid_grammar_obeys_gr1_through_gr7() {
    let parsed = parse_hashid("bead-me-up-3e9.01.2").expect("valid hashid");
    assert_eq!(parsed.prefix, "bead-me-up");
    assert_eq!(parsed.hash, "3e9");
    assert_eq!(parsed.child_path, vec![1, 2]);
    assert_eq!(parsed.canonical, "bead-me-up-3e9.1.2");

    assert!(is_valid_hashid("req-order-8cda"));
    assert!(is_valid_hashid("external:jira-123"));
    assert!(!is_valid_hashid("REQ-001"));
    assert!(!is_valid_hashid("br-8cda."));
    assert!(!is_valid_hashid("br-8cda.4294967296"));
}

/// covers: kit-lattice-3f9k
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

/// covers: kit-outcome-q11c
#[test]
fn evidence_outcome_derives_verified_strictly_and_fails_closed() {
    let valid = evaluate_evidence_outcome(sample_verified_input()).expect("valid outcome");
    assert!(valid.is_verified());
    assert_eq!(
        valid.covers,
        vec!["inv-kit-3f9k", "req-order-8cda", "req-order-8cda.1"]
    );

    let mut stale = sample_verified_input();
    stale.source_validity = SourceValidity::Stale;
    let stale_outcome = evaluate_evidence_outcome(stale).expect("stale outcome evaluates");
    assert!(!stale_outcome.is_verified());

    let mut contradictory = sample_verified_input();
    contradictory.incomplete_coverage_reasons = vec!["skipped_live_e2e".to_owned()];
    assert_eq!(
        evaluate_evidence_outcome(contradictory),
        Err(EvidenceViolation::CompleteCoverageWithIncompleteReasons)
    );

    let mut fake_replay = sample_verified_input();
    fake_replay.absence_only_classes = vec!["external_api_secret".to_owned()];
    assert_eq!(
        evaluate_evidence_outcome(fake_replay),
        Err(EvidenceViolation::ReplayableWithAbsenceOnlyClasses)
    );

    let mut bad_id = sample_verified_input();
    bad_id.covers = vec!["REQ-001".to_owned()];
    assert_eq!(
        evaluate_evidence_outcome(bad_id),
        Err(EvidenceViolation::InvalidHashId("REQ-001".to_owned()))
    );
}

/// covers: kit-authority-7a1c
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

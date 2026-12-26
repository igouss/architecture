#![no_std]
#![deny(
    clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::panic_in_result_fn,
    clippy::indexing_slicing, clippy::arithmetic_side_effects,
    clippy::todo, clippy::unimplemented, clippy::unreachable,
    clippy::print_stdout, clippy::print_stderr, clippy::dbg_macro,
)]

extern crate alloc;

pub mod attestation;

pub use attestation::{
    AuthorityLevel, ClaimClass, ClaimLatticeViolation, CoverageKind, ENVIRONMENT_ATTESTATION_SCHEMA,
    EVIDENCE_OUTCOME_SCHEMA, EnvironmentReadiness, EvidenceLevel, EvidenceOutcomeInput,
    EvidenceStatus, EvidenceViolation, IdempotencyDecision, ParsedHashId, REQ_TOON_FORMAT,
    ReplayCompleteness, RunIdentity, SourceAuthorityEntry, SourceValidity, TypedEvidenceOutcome,
    check_idempotency, evaluate_environment_readiness, evaluate_evidence_outcome, is_valid_hashid,
    may_justify, parse_hashid,
};

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LimitExceeded {
    TooLong { max: usize, actual: usize },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundedString<const N: usize> {
    inner: String,
}

impl<const N: usize> BoundedString<N> {
    pub fn parse(raw: String) -> Result<Self, LimitExceeded> {
        let actual = raw.len();
        if actual > N {
            Err(LimitExceeded::TooLong { max: N, actual })
        } else {
            Ok(Self { inner: raw })
        }
    }

    pub fn as_str(&self) -> &str {
        self.inner.as_str()
    }

    pub fn byte_len(&self) -> usize {
        self.inner.len()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundedVec<T, const N: usize> {
    inner: Vec<T>,
}

impl<T, const N: usize> BoundedVec<T, N> {
    pub fn new() -> Self {
        Self { inner: Vec::new() }
    }

    pub fn parse(items: Vec<T>) -> Result<Self, LimitExceeded> {
        let actual = items.len();
        if actual > N {
            Err(LimitExceeded::TooLong { max: N, actual })
        } else {
            Ok(Self { inner: items })
        }
    }

    pub fn as_slice(&self) -> &[T] {
        self.inner.as_slice()
    }

    pub fn len(&self) -> usize {
        self.inner.len()
    }

    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }
}

impl<T, const N: usize> Default for BoundedVec<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundedMap<K, V, const N: usize> {
    inner: BTreeMap<K, V>,
}

impl<K: Ord, V, const N: usize> BoundedMap<K, V, N> {
    pub fn new() -> Self {
        Self {
            inner: BTreeMap::new(),
        }
    }

    pub fn parse(entries: BTreeMap<K, V>) -> Result<Self, LimitExceeded> {
        let actual = entries.len();
        if actual > N {
            Err(LimitExceeded::TooLong { max: N, actual })
        } else {
            Ok(Self { inner: entries })
        }
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        self.inner.get(key)
    }

    pub fn len(&self) -> usize {
        self.inner.len()
    }

    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    pub fn iter(&self) -> alloc::collections::btree_map::Iter<'_, K, V> {
        self.inner.iter()
    }
}

impl<K: Ord, V, const N: usize> Default for BoundedMap<K, V, N> {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Applied<S> {
    Applied(S),
    Impossible(S),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome<Fact, Request, Reply, const MAX_FACTS: usize = 32, const MAX_REQUESTS: usize = 32> {
    pub facts: BoundedVec<Fact, MAX_FACTS>,
    pub requests: BoundedVec<Request, MAX_REQUESTS>,
    pub reply: Reply,
}

pub type Decided<A> = Result<
    Outcome<<A as Aggregate>::Fact, <A as Aggregate>::Request, <A as Aggregate>::Reply>,
    <A as Aggregate>::Rejection,
>;

pub trait Aggregate {
    type State;
    type Command;
    type Fact;
    type Request;
    type Reply;
    type Rejection;
    type Envelope;

    fn initial() -> Self::State;
    fn decide(state: &Self::State, command: Self::Command, env: &Self::Envelope) -> Decided<Self>;
    fn apply(state: Self::State, fact: &Self::Fact) -> Applied<Self::State>;

    fn evolve(state: Self::State, fact: &Self::Fact) -> Self::State {
        match Self::apply(state, fact) {
            Applied::Applied(next) | Applied::Impossible(next) => next,
        }
    }
}

#![no_std]
#![deny(
    clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::panic_in_result_fn,
    clippy::indexing_slicing, clippy::arithmetic_side_effects,
    clippy::todo, clippy::unimplemented, clippy::unreachable,
    clippy::print_stdout, clippy::print_stderr, clippy::dbg_macro,
    clippy::struct_excessive_bools, clippy::fn_params_excessive_bools,
    clippy::cognitive_complexity, clippy::too_many_lines,
)]

extern crate alloc;

use alloc::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Applied<S> {
    Applied(S),
    Impossible(S),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome<Fact, Request, Reply> {
    pub facts: Vec<Fact>,
    pub requests: Vec<Request>,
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

import type { BoundedArray } from "./bounded.ts"

export type Applied<S> =
  | { readonly _tag: "Applied"; readonly state: S }
  | { readonly _tag: "Impossible"; readonly state: S }

export interface Outcome<Fact, Request, Reply> {
  readonly facts: BoundedArray<Fact>
  readonly requests: BoundedArray<Request>
  readonly reply: Reply
}

export type Decided<Fact, Request, Reply, Rejection> =
  | { readonly _tag: "Ok"; readonly value: Outcome<Fact, Request, Reply> }
  | { readonly _tag: "Rejected"; readonly rejection: Rejection }

export interface Aggregate<State, Command, Fact, Request, Reply, Rejection, Env> {
  readonly initial: () => State
  readonly decide: (state: State, command: Command, env: Env) => Decided<Fact, Request, Reply, Rejection>
  readonly apply: (state: State, fact: Fact) => Applied<State>
}

export const evolve = <State, Fact>(
  apply: (state: State, fact: Fact) => Applied<State>,
  state: State,
  fact: Fact,
): State => apply(state, fact).state

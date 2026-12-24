set shell := ["bash", "-euo", "pipefail", "-c"]

default: check

# Verify starter templates available in this environment
check: check-ts check-rust

check-ts:
    cd templates/typescript && node packages/checks/src/check.mjs && node --test packages/kit/tests/*.test.ts packages/checks/tests/*.test.mjs

check-rust:
    cd templates/rust && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && cargo run -p checks -- check

check-blood:
    cd templates/blood && blood check && blood lint && blood test --all-reaching && blood run checks.main

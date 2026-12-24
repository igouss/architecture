set shell := ["bash", "-euo", "pipefail", "-c"]

default: check

# Verify all starter templates available in this environment
check: check-ts check-blood

check-ts:
    cd templates/typescript && node packages/checks/src/check.mjs

check-blood:
    cd templates/blood && blood check && blood lint && blood test --all-reaching && blood run checks.main

check-rust:
    cd templates/rust && cargo clippy --workspace --all-targets -- -D warnings && cargo run -p checks -- check

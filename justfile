set shell := ["bash", "-euo", "pipefail", "-c"]

default: check

# Verify all starter templates and negative fixtures with arch-check
check: check-ts check-rust check-blood-arch

check-ts:
    cd templates/typescript && arch-check check . && arch-check fixtures tests/fixtures/foundations && node --test packages/kit/tests/*.test.ts

check-rust:
    cd templates/rust && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && arch-check check . && arch-check fixtures tests/fixtures/foundations

check-blood-arch:
    cd templates/blood && arch-check check . && arch-check fixtures tests/fixtures/foundations

check-blood: check-blood-arch
    cd templates/blood && blood check && blood lint && blood test --all-reaching

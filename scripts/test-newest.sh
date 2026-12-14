#!/usr/bin/env bash
#
# Runs the tests on the newest uuid, which Cargo.lock does not hold where it needs a Rust newer
# than 1.85, so that a release of uuid that breaks the library is seen before a program meets it.
# It needs a Rust that the newest uuid builds on.
#
# It puts Cargo.lock back as it was.

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

LOCK="$(mktemp)"
cp Cargo.lock "$LOCK"
trap 'cp "$LOCK" Cargo.lock; rm -f "$LOCK"' EXIT

# Cargo prefers a version that builds on the rust-version of Cargo.toml. This asks for the newest.
CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=allow cargo update --quiet uuid
cargo tree --locked --edges normal

cargo test --locked

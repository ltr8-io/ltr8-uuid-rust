#!/usr/bin/env bash
#
# Runs the tests on the oldest dependencies that Cargo.toml admits: uuid and ltr8-unicode-units for
# the library, and serde_json for the tests. A program that uses this library may hold its own uuid
# at any version from there, and Cargo.lock holds the newest that builds on Rust 1.85.
#
# It puts Cargo.lock back as it was.

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

LOCK="$(mktemp)"
cp Cargo.lock "$LOCK"
trap 'cp "$LOCK" Cargo.lock; rm -f "$LOCK"' EXIT

cargo update --quiet uuid --precise 1.6.0
cargo update --quiet ltr8-unicode-units --precise 1.0.0
cargo update --quiet serde_json --precise 1.0.30
cargo tree --locked --edges normal

cargo test --locked

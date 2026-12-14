#!/usr/bin/env bash
#
# Runs the tests on the oldest dependency that Cargo.toml admits. A program that uses this library
# may hold its own at any version from there, and Cargo.lock only ever tests the newest.
#
# It puts Cargo.lock back as it was.

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

LOCK="$(mktemp)"
cp Cargo.lock "$LOCK"
trap 'cp "$LOCK" Cargo.lock; rm -f "$LOCK"' EXIT

cargo update --quiet uuid --precise 1.6.0
cargo tree --locked --edges normal

cargo test --locked

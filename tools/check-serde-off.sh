#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# tests/serde-off must compile with the `serde` feature (the control) and fail on the missing `Serialize` without it.
set -u
manifest=tests/serde-off/Cargo.toml
cargo check --manifest-path "$manifest" --features serde || { echo "check-serde-off: the control did not compile"; exit 1; }
if out=$(cargo check --manifest-path "$manifest" --color never 2>&1); then
  echo "check-serde-off: it compiled without the serde feature"; exit 1
fi
printf '%s\n' "$out"
grep -qF 'error[E0277]: the trait bound `Secret<String>: serde::Serialize` is not satisfied' <<<"$out" ||
  { echo "check-serde-off: it failed, but not on the missing Serialize"; exit 1; }
echo "check-serde-off: ok"

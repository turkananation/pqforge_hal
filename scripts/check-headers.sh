#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

if [[ ! -f cbindgen.toml ]]; then
    echo "header check: cbindgen.toml is missing" >&2
    exit 1
fi

ffi_manifest="crates/pqforge-hal-ffi/Cargo.toml"
if [[ ! -f "$ffi_manifest" ]]; then
    echo "header check: cbindgen.toml present; no C ABI crate in this packet yet"
    exit 0
fi

if ! command -v cbindgen >/dev/null 2>&1; then
    echo "header check: cbindgen is required when pqforge-hal-ffi is present" >&2
    exit 1
fi

expected="include/pqforge_hal.h"
if [[ ! -f "$expected" ]]; then
    echo "header check: missing $expected" >&2
    exit 1
fi

tmp="$(mktemp)"
trap 'rm -f "$tmp"' EXIT

cbindgen --config cbindgen.toml --crate pqforge-hal-ffi --output "$tmp" 2>/dev/null
diff -u "$expected" "$tmp"

cc -std=c11 -Wall -Wextra -Werror -fsyntax-only -Iinclude tests/ffi_header_smoke.c
printf '#include "pqforge_hal.h"\nint main() { return PQFORGE_OK; }\n' \
    | c++ -std=c++17 -Wall -Wextra -Werror -fsyntax-only -x c++ -Iinclude -

echo "header check: passed (cbindgen diff, C11 smoke, C++17 include)"

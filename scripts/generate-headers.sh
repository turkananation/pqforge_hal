#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

scripts/generate-register-schema.sh
cbindgen --config cbindgen.toml --crate pqforge-hal-ffi --output include/pqforge_hal.h 2>/dev/null
cc -std=c11 -Wall -Wextra -Werror -fsyntax-only -Iinclude tests/ffi_header_smoke.c

echo "headers generated: include/pqforge_hal.h and include/pqforge_hal_regs.hpp"

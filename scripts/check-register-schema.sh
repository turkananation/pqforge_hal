#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

python3 scripts/gen_register_schema.py --check
c++ -std=c++17 -Wall -Wextra -Werror -fsyntax-only -Iinclude tests/regs_header_smoke.cpp

echo "register schema: passed (generated files fresh, C++17 header smoke)"

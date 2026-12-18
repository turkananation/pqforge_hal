#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

for crate in pqforge-hal-regs pqforge-hal-mmio pqforge-hal-core; do
    cargo build -p "$crate" --target riscv32imac-unknown-none-elf --release --locked
done

echo "no-std check: passed (regs, mmio, and core build for riscv32imac)"

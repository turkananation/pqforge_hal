#!/usr/bin/env python3
"""Generate the Rust register contract and C++ register header.

The single source of truth is ``register_schema.toml`` at the repository root.
This script validates the schema and emits:

  crates/pqforge-hal-regs/src/generated.rs
  include/pqforge_hal_regs.hpp

Run with ``--check`` to fail when either generated file is stale.
"""

from __future__ import annotations

import argparse
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCHEMA = ROOT / "register_schema.toml"
RUST_OUT = ROOT / "crates" / "pqforge-hal-regs" / "src" / "generated.rs"
CPP_OUT = ROOT / "include" / "pqforge_hal_regs.hpp"

# Access policies a register may declare in the schema.
ACCESS_KINDS = {"rw", "ro", "wo", "w1c"}
ACCESS_ENUM = {
    "rw": "ReadWrite",
    "ro": "ReadOnly",
    "wo": "WriteOnly",
    "w1c": "WriteOneToClear",
}


class SchemaError(Exception):
    """Raised when the schema violates an invariant."""


def fail(message: str) -> None:
    raise SchemaError(message)


def snake_upper(name: str) -> str:
    """DescriptorSlot -> DESCRIPTOR_SLOT."""
    out = []
    for index, char in enumerate(name):
        if char.isupper() and index and not name[index - 1].isupper():
            out.append("_")
        out.append(char.upper())
    return "".join(out)


def pascal(name: str) -> str:
    """H2D_RING_OFFSET -> H2dRingOffset."""
    return "".join(part.capitalize() for part in name.split("_"))


def hex_u32(value: int, cpp: bool = False) -> str:
    if value > 0xFFFF_FFFF:
        fail(f"value {value:#x} does not fit u32")
    digits = f"{value:08X}"
    separator = "'" if cpp else "_"
    grouped = f"{digits[:4]}{separator}{digits[4:]}"
    return f"0x{grouped}{'u' if cpp else ''}"


class Occupant:
    def __init__(self, name: str, offset: int, size: int, kind: str) -> None:
        self.name = name
        self.offset = offset
        self.size = size
        self.kind = kind


class Schema:
    def __init__(self, data: dict) -> None:
        self.data = data
        self.windows: list[dict] = []
        self.window_by_name: dict[str, dict] = {}
        self.registers: list[dict] = []
        self.register_by_name: dict[str, dict] = {}
        self.regions: list[dict] = []
        self.region_by_name: dict[str, dict] = {}
        self.types: list[dict] = []
        self.type_by_name: dict[str, dict] = {}
        self.blocks: list[dict] = []
        self.constants: list[dict] = []
        self.rust_names: dict[str, str] = {}
        self._load()
        self._validate()

    # -- loading ---------------------------------------------------------
    def _load(self) -> None:
        accelerator = self.data.get("accelerator", {})
        self.base = int(accelerator.get("base", 0))
        self.window_bytes = int(accelerator.get("window_bytes", 0))
        self.abi_version = int(accelerator.get("abi_version", 0))
        self.hardware_id = int(accelerator.get("hardware_id", 0))
        if not self.base or not self.window_bytes:
            fail("accelerator.base and accelerator.window_bytes are required")

        for window in self.data.get("windows", []):
            window = dict(window)
            window["offset"] = int(window["offset"])
            window["size"] = int(window["size"])
            self.windows.append(window)
            self.window_by_name[window["name"]] = window

        for register in self.data.get("registers", []):
            register = dict(register)
            register["offset"] = int(register["offset"])
            register.setdefault("bits", {})
            register.setdefault("access", "rw")
            register.setdefault("production", True)
            self.registers.append(register)
            self.register_by_name[register["name"]] = register

        for type_ in self.data.get("types", []):
            type_ = dict(type_)
            type_["size"] = int(type_["words"]) * 4
            self.types.append(type_)
            self.type_by_name[type_["name"]] = type_

        for region in self.data.get("regions", []):
            region = dict(region)
            region["offset"] = int(region["offset"])
            if "entries" in region:
                element = self.type_by_name.get(region["element"])
                if element is None:
                    fail(f"region {region['name']} uses unknown element {region['element']}")
                region["entry_bytes"] = element["size"]
                region["size"] = int(region["entries"]) * element["size"]
            else:
                region["size"] = int(region["bytes"])
            self.regions.append(region)
            self.region_by_name[region["name"]] = region

        for block in self.data.get("blocks", []):
            block = dict(block)
            block["fields"] = [dict(field) for field in block.get("fields", [])]
            self.blocks.append(block)

        self.constants = [dict(constant) for constant in self.data.get("constants", [])]
        self.instruction_count = int(self.data.get("instruction", {}).get("count", 0))

    # -- validation ------------------------------------------------------
    def _claim(self, name: str, owner: str) -> None:
        previous = self.rust_names.get(name)
        if previous is not None:
            fail(f"duplicate generated name {name}: {previous} and {owner}")
        self.rust_names[name] = owner

    def _validate(self) -> None:
        if not self.windows:
            fail("at least one window is required")

        # Windows: aligned, sorted, inside the accelerator window, disjoint.
        ordered = sorted(self.windows, key=lambda window: window["offset"])
        if [window["name"] for window in ordered] != [window["name"] for window in self.windows]:
            fail("windows must be listed in ascending offset order")
        previous_end = 0
        for window in ordered:
            offset, size = window["offset"], window["size"]
            if offset % 4096 or size % 4096 or size == 0:
                fail(f"window {window['name']} is not 4 KiB aligned")
            if offset < previous_end:
                fail(f"window {window['name']} overlaps the previous window")
            if offset + size > self.window_bytes:
                fail(f"window {window['name']} exceeds the accelerator window")
            previous_end = offset + size
            self._claim(f"{window['rust_prefix']}_WINDOW_OFFSET", window["name"])
            self._claim(f"{window['rust_prefix']}_WINDOW_BYTES", window["name"])

        self._claim("ACCELERATOR_BASE", "accelerator")
        self._claim("ACCELERATOR_WINDOW_BYTES", "accelerator")
        self._claim("ABI_VERSION", "accelerator")
        self._claim("HARDWARE_ID", "accelerator")
        self._claim("WINDOW_COUNT", "accelerator")

        # Registers: inside their window, aligned, disjoint.
        for window in self.windows:
            occupants: list[Occupant] = []
            for register in self.registers:
                if register["window"] != window["name"]:
                    continue
                offset = register["offset"]
                if offset % 4:
                    fail(f"register {register['name']} is not 4-byte aligned")
                if offset + 4 > window["size"]:
                    fail(f"register {register['name']} is outside window {window['name']}")
                if register["access"] not in ACCESS_KINDS:
                    fail(
                        f"register {register['name']} has unknown access "
                        f"{register['access']!r}"
                    )
                self._claim(register["name"], register["name"])
                prefix = register.get("bit_prefix")
                for bit_name in register["bits"]:
                    if prefix is None:
                        fail(f"register {register['name']} has bits but no bit_prefix")
                    self._claim(f"{prefix}_{bit_name}", register["name"])
                occupants.append(Occupant(register["name"], offset, 4, "register"))

            for region in self.regions:
                if region["window"] != window["name"]:
                    continue
                offset, size = region["offset"], region["size"]
                if offset % 4:
                    fail(f"region {region['name']} is not 4-byte aligned")
                if offset + size > window["size"]:
                    fail(f"region {region['name']} is outside window {window['name']}")
                prefix = region["prefix"]
                self._claim(f"{prefix}_OFFSET", region["name"])
                self._claim(f"{prefix}_ABSOLUTE_OFFSET", region["name"])
                self._claim(f"{prefix}_BYTES", region["name"])
                if "entries" in region:
                    self._claim(f"{prefix}_ENTRIES", region["name"])
                    self._claim(f"{prefix}_ENTRY_BYTES", region["name"])
                occupants.append(Occupant(region["name"], offset, size, "region"))

            occupants.sort(key=lambda occupant: occupant.offset)
            previous = None
            for occupant in occupants:
                if previous is not None and occupant.offset < previous.offset + previous.size:
                    fail(
                        f"{occupant.kind} {occupant.name} overlaps {previous.kind} {previous.name} "
                        f"in window {window['name']}"
                    )
                previous = occupant

        # Types and their generated constants.
        for type_ in self.types:
            prefix = snake_upper(type_["name"])
            self._claim(f"{prefix}_WORDS", type_["name"])
            self._claim(f"{prefix}_BYTES", type_["name"])
            fields = type_.get("field_names", [])
            if fields and len(fields) != type_["words"]:
                fail(f"type {type_['name']} has {len(fields)} field names for {type_['words']} words")

        # OTP/eFuse must never live in the mailbox window.
        mailbox = self.window_by_name.get("mailbox")
        for region in self.regions:
            if region.get("kind") == "otp" and mailbox is not None and region["window"] == "mailbox":
                fail(f"OTP region {region['name']} must not be inside the mailbox window")

        # Instruction geometry.
        if self.instruction_count:
            self._claim("INSTRUCTION_COUNT", "instruction")
            self._claim("INSTRUCTION_RAM_BYTES", "instruction")

        # Constants.
        for constant in self.constants:
            self._claim(constant["name"], "constant")
            if "window_size" in constant:
                window = self.window_by_name.get(constant["window_size"])
                if window is None:
                    fail(f"constant {constant['name']} names unknown window {constant['window_size']}")

        # Blocks: resolve fields, then require exact window coverage.
        for block in self.blocks:
            window = self.window_by_name.get(block["window"])
            if window is None:
                fail(f"block {block['name']} names unknown window {block['window']}")
            resolved: list[dict] = []
            seen: set[str] = set()
            for field in block["fields"]:
                if field["name"] in seen:
                    fail(f"block {block['name']} repeats field {field['name']}")
                seen.add(field["name"])
                if "register" in field:
                    register = self.register_by_name.get(field["register"])
                    if register is None:
                        fail(f"block {block['name']} names unknown register {field['register']}")
                    if register["window"] != window["name"]:
                        fail(
                            f"block {block['name']} field {field['name']} register is in another window"
                        )
                    field["offset"] = register["offset"]
                    field["kind"] = "u32"
                elif "region" in field:
                    region = self.region_by_name.get(field["region"])
                    if region is None:
                        fail(f"block {block['name']} names unknown region {field['region']}")
                    if region["window"] != window["name"]:
                        fail(
                            f"block {block['name']} field {field['name']} region is in another window"
                        )
                    field["offset"] = region["offset"]
                    field["kind"] = "region"
                    field["region_data"] = region
                elif "element" in field:
                    element = self.type_by_name.get(field["element"])
                    if element is None:
                        fail(f"block {block['name']} names unknown element {field['element']}")
                    field.setdefault("offset", 0)
                    field["kind"] = "element_array"
                    field["element_size"] = element["size"]
                    field["count"] = int(field["count"])
                else:
                    fail(f"block {block['name']} field {field['name']} has no source")
                field["offset"] = int(field["offset"])
                resolved.append(field)
            resolved.sort(key=lambda field: field["offset"])
            previous_end = 0
            for field in resolved:
                if field["offset"] < previous_end:
                    fail(f"block {block['name']} field {field['name']} overlaps its predecessor")
                previous_end = field["offset"] + self._field_size(field)
            if previous_end > window["size"]:
                fail(f"block {block['name']} exceeds window {window['name']}")
            block["resolved_fields"] = resolved
            block["window_data"] = window

    @staticmethod
    def _field_size(field: dict) -> int:
        if field["kind"] == "u32":
            return 4
        if field["kind"] == "region":
            return field["region_data"]["size"]
        if field["kind"] == "element_array":
            return field["element_size"] * field["count"]
        fail(f"unknown field kind {field['kind']}")
        return 0


# ---------------------------------------------------------------------------
# Rust generation
# ---------------------------------------------------------------------------


def rust_type(field: dict) -> str:
    if field["kind"] == "u32":
        return "u32"
    if field["kind"] == "region":
        region = field["region_data"]
        if "entries" in region:
            return f"[{region['element']}; {region['prefix']}_ENTRIES as usize]"
        return f"[u8; {region['prefix']}_BYTES as usize]"
    if field["kind"] == "element_array":
        return f"[{field['element']}; {field['count']}]"
    fail(f"unknown field kind {field['kind']}")
    return ""


def generate_rust(schema: Schema) -> str:
    lines: list[str] = []
    add = lines.append

    add("//! Generated register contract. Do not edit by hand.")
    add("//!")
    add("//! Source: `register_schema.toml`; regenerate with")
    add("//! `scripts/generate-register-schema.sh` and verify with")
    add("//! `scripts/check-register-schema.sh`.")
    add("")
    add("// ---------------------------------------------------------------------------")
    add("// Types")
    add("// ---------------------------------------------------------------------------")
    add("")

    for type_ in schema.types:
        add(f"/// {type_['description']}")
        add("#[repr(C)]")
        add("#[derive(Clone, Copy, Debug, Eq, PartialEq)]")
        add(f"pub struct {type_['name']} {{")
        names = type_.get("field_names") or [f"word{index}" for index in range(type_["words"])]
        for index, name in enumerate(names):
            add(f"    /// Word {index}: `{name}`.")
            add(f"    pub {name}: u32,")
        add("}")
        add("")
        add(
            f"const _: () = assert!(core::mem::size_of::<{type_['name']}>() "
            f"== {snake_upper(type_['name'])}_BYTES as usize);"
        )
        add("")

    add("// ---------------------------------------------------------------------------")
    add("// Window geometry")
    add("// ---------------------------------------------------------------------------")
    add("")
    add(f"/// Base address of the accelerator window.")
    add(f"pub const ACCELERATOR_BASE: u32 = {hex_u32(schema.base)};")
    add("/// Total size of the accelerator window in bytes.")
    add(f"pub const ACCELERATOR_WINDOW_BYTES: u32 = {hex_u32(schema.window_bytes)};")
    add("/// Number of mapped windows.")
    add(f"pub const WINDOW_COUNT: u32 = {len(schema.windows)};")
    add("")
    for window in schema.windows:
        prefix = window["rust_prefix"]
        add(f"/// {window['description']}")
        add(f"pub const {prefix}_WINDOW_OFFSET: u32 = {hex_u32(window['offset'])};")
        add(f"/// Size of the {window['name']} window in bytes.")
        add(f"pub const {prefix}_WINDOW_BYTES: u32 = {hex_u32(window['size'])};")
        add("")

    add("// ---------------------------------------------------------------------------")
    add("// Registers and bit positions")
    add("// ---------------------------------------------------------------------------")
    add("")
    add("/// Access policy of one register as seen from the bus master.")
    add("#[derive(Clone, Copy, Debug, Eq, PartialEq)]")
    add("pub enum Access {")
    add("    /// Readable and writable.")
    add("    ReadWrite,")
    add("    /// Readable only.")
    add("    ReadOnly,")
    add("    /// Writable only; a read does not return stored data.")
    add("    WriteOnly,")
    add("    /// Readable; writing one clears the addressed latched bit.")
    add("    WriteOneToClear,")
    add("}")
    add("")
    for register in schema.registers:
        add(f"/// {register['description']}")
        add(f"pub const {register['name']}: u32 = {hex_u32(register['offset'])};")
        add(
            f"/// Access policy of `{register['name']}`."
        )
        add(
            f"pub const {register['name']}_ACCESS: Access = "
            f"Access::{ACCESS_ENUM[register['access']]};"
        )
        if not register["production"]:
            add(
                f"/// `{register['name']}` is a non-production diagnostic register."
            )
            add(f"pub const {register['name']}_PRODUCTION_ALLOWED: bool = false;")
        prefix = register.get("bit_prefix")
        for bit_name, bit in register["bits"].items():
            add(f"/// `{register['name']}.{bit_name}`: bit {bit}.")
            add(f"pub const {prefix}_{bit_name}: u32 = 1 << {bit};")
        add("")

    add("// ---------------------------------------------------------------------------")
    add("// ABI and policy constants")
    add("// ---------------------------------------------------------------------------")
    add("")
    add("/// ABI version reported by `CSR.VERSION` and the C header.")
    add(f"pub const ABI_VERSION: u32 = {schema.abi_version};")
    add("/// Hardware identifier expected in `CSR.VERSION` bits 31..16.")
    add(f"pub const HARDWARE_ID: u32 = {hex_u32(schema.hardware_id)};")
    for type_ in schema.types:
        prefix = snake_upper(type_["name"])
        add(f"/// Words in one `{type_['name']}`.")
        add(f"pub const {prefix}_WORDS: u32 = {type_['words']};")
        add(f"/// Bytes in one `{type_['name']}`.")
        add(f"pub const {prefix}_BYTES: u32 = {type_['size']};")
    if schema.instruction_count:
        add("/// Number of microcode instructions.")
        add(f"pub const INSTRUCTION_COUNT: u32 = {schema.instruction_count};")
        add("/// Total instruction RAM size in bytes.")
        add("pub const INSTRUCTION_RAM_BYTES: u32 = INSTRUCTION_COUNT * INSTRUCTION_BYTES;")
    for constant in schema.constants:
        add(f"/// {constant['description']}")
        if "window_size" in constant:
            window = schema.window_by_name[constant["window_size"]]
            add(f"pub const {constant['name']}: u32 = {window['rust_prefix']}_WINDOW_BYTES;")
        else:
            add(f"pub const {constant['name']}: u32 = {hex_u32(int(constant['value']))};")
    add("")

    add("// ---------------------------------------------------------------------------")
    add("// Rings, payload RAM, and one-way storage")
    add("// ---------------------------------------------------------------------------")
    add("")
    for region in schema.regions:
        prefix = region["prefix"]
        add(f"/// {region['description']}")
        add(f"pub const {prefix}_OFFSET: u32 = {hex_u32(region['offset'])};")
        window = schema.window_by_name[region["window"]]
        add(f"/// Absolute offset of `{region['name']}` from the accelerator base.")
        add(
            f"pub const {prefix}_ABSOLUTE_OFFSET: u32 = "
            f"{window['rust_prefix']}_WINDOW_OFFSET + {prefix}_OFFSET;"
        )
        add(f"/// Size of `{region['name']}` in bytes.")
        add(f"pub const {prefix}_BYTES: u32 = {hex_u32(region['size'])};")
        if "entries" in region:
            add(f"/// Number of entries in `{region['name']}`.")
            add(f"pub const {prefix}_ENTRIES: u32 = {region['entries']};")
            add(f"/// Bytes per entry in `{region['name']}`.")
            add(f"pub const {prefix}_ENTRY_BYTES: u32 = {region['entry_bytes']};")
        add("")

    add("// ---------------------------------------------------------------------------")
    add("// Window blocks")
    add("// ---------------------------------------------------------------------------")
    add("")
    for block in schema.blocks:
        add(f"/// {block['description']}")
        add("#[repr(C)]")
        add("#[derive(Clone, Copy, Debug)]")
        add(f"pub struct {block['name']} {{")
        reserved_index = 0
        cursor = 0
        for field in block["resolved_fields"]:
            gap = field["offset"] - cursor
            if gap:
                add("    /// Reserved.")
                add(f"    pub reserved_{reserved_index}: [u8; {gap}],")
                reserved_index += 1
            add(f"    /// `{field['name']}`.")
            add(f"    pub {field['name']}: {rust_type(field)},")
            cursor = field["offset"] + Schema._field_size(field)
        window = block["window_data"]
        gap = window["size"] - cursor
        if gap:
            add("    /// Reserved to the window boundary.")
            add(f"    pub reserved_{reserved_index}: [u8; {gap}],")
        add("}")
        add("")
        add(
            f"const _: () = assert!(core::mem::size_of::<{block['name']}>() "
            f"== {window['rust_prefix']}_WINDOW_BYTES as usize);"
        )
        for field in block["resolved_fields"]:
            add(
                f"const _: () = assert!(core::mem::offset_of!({block['name']}, {field['name']}) "
                f"== {field['offset']});"
            )
        add("")

    add("// ---------------------------------------------------------------------------")
    add("// Structural invariants")
    add("// ---------------------------------------------------------------------------")
    add("")
    ordered = schema.windows
    for index in range(len(ordered) - 1):
        left, right = ordered[index], ordered[index + 1]
        add(
            f"const _: () = assert!({left['rust_prefix']}_WINDOW_OFFSET + "
            f"{left['rust_prefix']}_WINDOW_BYTES <= {right['rust_prefix']}_WINDOW_OFFSET);"
        )
    last = ordered[-1]
    add(
        f"const _: () = assert!({last['rust_prefix']}_WINDOW_OFFSET + "
        f"{last['rust_prefix']}_WINDOW_BYTES <= ACCELERATOR_WINDOW_BYTES);"
    )
    for region in schema.regions:
        prefix = region["prefix"]
        if "entries" in region:
            add(
                f"const _: () = assert!({prefix}_BYTES == {prefix}_ENTRIES * {prefix}_ENTRY_BYTES);"
            )
        add(f"const _: () = assert!({prefix}_OFFSET.is_multiple_of(4));")
    for region in schema.regions:
        if region.get("kind") != "otp":
            continue
        prefix = region["prefix"]
        add(
            f"const _: () = assert!({prefix}_ABSOLUTE_OFFSET + {prefix}_BYTES "
            f"<= MAILBOX_WINDOW_OFFSET || {prefix}_ABSOLUTE_OFFSET "
            f">= MAILBOX_WINDOW_OFFSET + MAILBOX_WINDOW_BYTES);"
        )
    add("")

    return "\n".join(lines)


# ---------------------------------------------------------------------------
# C++ generation
# ---------------------------------------------------------------------------


def cpp_type(field: dict) -> str:
    if field["kind"] == "u32":
        return "std::uint32_t"
    if field["kind"] == "region":
        region = field["region_data"]
        if "entries" in region:
            return f"{region['element']}[{region['entries']}]"
        return f"std::uint8_t[{region['size']}]"
    if field["kind"] == "element_array":
        return f"{field['element']}[{field['count']}]"
    fail(f"unknown field kind {field['kind']}")
    return ""


def cpp_field_decl(field: dict) -> str:
    if field["kind"] == "u32":
        return f"std::uint32_t {field['name']};"
    if field["kind"] == "region":
        region = field["region_data"]
        if "entries" in region:
            return f"{region['element']} {field['name']}[{region['entries']}];"
        return f"std::uint8_t {field['name']}[{region['size']}];"
    if field["kind"] == "element_array":
        return f"{field['element']} {field['name']}[{field['count']}];"
    fail(f"unknown field kind {field['kind']}")
    return ""


def generate_cpp(schema: Schema) -> str:
    lines: list[str] = []
    add = lines.append

    add("// Generated register header. Do not edit by hand.")
    add("//")
    add("// Source: register_schema.toml; regenerate with")
    add("// scripts/generate-register-schema.sh and verify with")
    add("// scripts/check-register-schema.sh.")
    add("//")
    add("// Constant naming: SCREAMING_SNAKE Rust names become kPascalCase.")
    add("")
    add("#ifndef PQFORGE_HAL_REGS_HPP")
    add("#define PQFORGE_HAL_REGS_HPP")
    add("")
    add("#include <cstddef>")
    add("#include <cstdint>")
    add("")
    add("namespace pqforge {")
    add("namespace regs {")
    add("")

    add("// Types")
    add("")
    for type_ in schema.types:
        add(f"// {type_['description']}")
        add(f"struct {type_['name']} {{")
        names = type_.get("field_names") or [f"word{index}" for index in range(type_["words"])]
        for index, name in enumerate(names):
            add(f"    // Word {index}: `{name}`.")
            add(f"    std::uint32_t {name};")
        add("};")
        add(
            f"static_assert(sizeof({type_['name']}) == {type_['size']}, "
            f"\"{type_['name']} size drift\");"
        )
        add("")

    add("// Window geometry")
    add("")
    add("inline constexpr std::uint32_t kAcceleratorBase = " + hex_u32(schema.base, cpp=True) + ";")
    add(
        "inline constexpr std::uint32_t kAcceleratorWindowBytes = "
        + hex_u32(schema.window_bytes, cpp=True)
        + ";"
    )
    for window in schema.windows:
        prefix = window["cpp_name"]
        add(f"// {window['description']}")
        add(f"inline constexpr std::uint32_t k{prefix}WindowOffset = {hex_u32(window['offset'], cpp=True)};")
        add(f"inline constexpr std::uint32_t k{prefix}WindowBytes = {hex_u32(window['size'], cpp=True)};")
    add("")

    add("// Registers and bit positions")
    add("")
    add("// Access policy of one register as seen from the bus master.")
    add("enum class Access : std::uint8_t {")
    add("    ReadWrite,")
    add("    ReadOnly,")
    add("    WriteOnly,")
    add("    WriteOneToClear,")
    add("};")
    for register in schema.registers:
        add(f"// {register['description']}")
        add(f"inline constexpr std::uint32_t k{pascal(register['name'])} = {hex_u32(register['offset'], cpp=True)};")
        add(
            f"inline constexpr Access k{pascal(register['name'])}Access = "
            f"Access::{ACCESS_ENUM[register['access']]};"
        )
        if not register["production"]:
            add(
                f"inline constexpr bool k{pascal(register['name'])}ProductionAllowed = false;"
            )
        prefix = register.get("bit_prefix")
        for bit_name, bit in register["bits"].items():
            add(
                f"inline constexpr std::uint32_t k{pascal(prefix + '_' + bit_name)} = "
                f"std::uint32_t{{1}} << {bit};"
            )
    add("")

    add("// ABI and policy constants")
    add("")
    add(f"inline constexpr std::uint32_t kAbiVersion = {schema.abi_version}u;")
    add(f"inline constexpr std::uint32_t kHardwareId = {hex_u32(schema.hardware_id, cpp=True)};")
    for type_ in schema.types:
        prefix = pascal(snake_upper(type_["name"]))
        add(f"inline constexpr std::uint32_t k{prefix}Words = {type_['words']}u;")
        add(f"inline constexpr std::uint32_t k{prefix}Bytes = {type_['size']}u;")
    if schema.instruction_count:
        add(f"inline constexpr std::uint32_t kInstructionCount = {schema.instruction_count}u;")
        add(
            "inline constexpr std::uint32_t kInstructionRamBytes = "
            "kInstructionCount * kInstructionBytes;"
        )
    for constant in schema.constants:
        add(f"// {constant['description']}")
        if "window_size" in constant:
            window = schema.window_by_name[constant["window_size"]]
            add(
                f"inline constexpr std::uint32_t k{pascal(constant['name'])} = "
                f"k{window['cpp_name']}WindowBytes;"
            )
        else:
            add(
                f"inline constexpr std::uint32_t k{pascal(constant['name'])} = "
                f"{hex_u32(int(constant['value']), cpp=True)};"
            )
    add("")

    add("// Rings, payload RAM, and one-way storage")
    add("")
    for region in schema.regions:
        prefix = pascal(region["prefix"])
        window = schema.window_by_name[region["window"]]
        add(f"// {region['description']}")
        add(f"inline constexpr std::uint32_t k{prefix}Offset = {hex_u32(region['offset'], cpp=True)};")
        add(
            f"inline constexpr std::uint32_t k{prefix}AbsoluteOffset = "
            f"k{window['cpp_name']}WindowOffset + k{prefix}Offset;"
        )
        add(f"inline constexpr std::uint32_t k{prefix}Bytes = {hex_u32(region['size'], cpp=True)};")
        if "entries" in region:
            add(f"inline constexpr std::uint32_t k{prefix}Entries = {region['entries']}u;")
            add(f"inline constexpr std::uint32_t k{prefix}EntryBytes = {region['entry_bytes']}u;")
    add("")

    add("// Window blocks")
    add("")
    for block in schema.blocks:
        window = block["window_data"]
        add(f"// {block['description']}")
        add(f"struct {block['name']} {{")
        reserved_index = 0
        cursor = 0
        for field in block["resolved_fields"]:
            gap = field["offset"] - cursor
            if gap:
                add(f"    std::uint8_t reserved_{reserved_index}[{gap}];")
                reserved_index += 1
            add(f"    {cpp_field_decl(field)}")
            cursor = field["offset"] + Schema._field_size(field)
        gap = window["size"] - cursor
        if gap:
            add(f"    std::uint8_t reserved_{reserved_index}[{gap}];")
        add("};")
        add(
            f"static_assert(sizeof({block['name']}) == k{window['cpp_name']}WindowBytes, "
            f"\"{block['name']} size drift\");"
        )
        for field in block["resolved_fields"]:
            if "register" in field:
                expected = f"k{pascal(field['register'])}"
            elif field["kind"] == "region":
                expected = f"k{pascal(field['region_data']['prefix'])}Offset"
            else:
                continue
            add(
                f"static_assert(offsetof({block['name']}, {field['name']}) == {expected}, "
                f"\"{block['name']}.{field['name']} offset drift\");"
            )
        add("")

    add("// Structural invariants")
    add("")
    for index in range(len(schema.windows) - 1):
        left, right = schema.windows[index], schema.windows[index + 1]
        add(
            f"static_assert(k{left['cpp_name']}WindowOffset + k{left['cpp_name']}WindowBytes "
            f"<= k{right['cpp_name']}WindowOffset, \"window overlap\");"
        )
    last = schema.windows[-1]
    add(
        f"static_assert(k{last['cpp_name']}WindowOffset + k{last['cpp_name']}WindowBytes "
        f"<= kAcceleratorWindowBytes, \"window outside accelerator range\");"
    )
    for region in schema.regions:
        prefix = pascal(region["prefix"])
        if "entries" in region:
            add(
                f"static_assert(k{prefix}Bytes == k{prefix}Entries * k{prefix}EntryBytes, "
                f"\"{region['name']} ring size drift\");"
            )
        add(f"static_assert(k{prefix}Offset % 4u == 0u, \"{region['name']} alignment\");")
    for region in schema.regions:
        if region.get("kind") != "otp":
            continue
        prefix = pascal(region["prefix"])
        add(
            f"static_assert(k{prefix}AbsoluteOffset + k{prefix}Bytes <= kMailboxWindowOffset "
            f"|| k{prefix}AbsoluteOffset >= kMailboxWindowOffset + kMailboxWindowBytes, "
            f"\"OTP must not live in the mailbox window\");"
        )
    add("")

    add("} // namespace regs")
    add("} // namespace pqforge")
    add("")
    add("#endif // PQFORGE_HAL_REGS_HPP")
    add("")

    return "\n".join(lines)


def region_field_name(field: dict) -> str:
    return field["region_data"]["prefix"]


# ---------------------------------------------------------------------------
# Entry point
# ---------------------------------------------------------------------------


def format_rust(source: str) -> str:
    """Run rustfmt so generated code matches the repository format gate."""
    rustfmt = shutil.which("rustfmt")
    if rustfmt is None:
        return source
    result = subprocess.run(
        [rustfmt, "--edition", "2024", "--emit", "stdout"],
        input=source,
        capture_output=True,
        text=True,
        check=False,
    )
    if result.returncode != 0:
        fail(f"rustfmt rejected the generated code: {result.stderr.strip()}")
    return result.stdout


def render() -> tuple[str, str]:
    with SCHEMA.open("rb") as handle:
        schema = Schema(tomllib.load(handle))
    return format_rust(generate_rust(schema)), generate_cpp(schema)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="fail if generated files are stale")
    args = parser.parse_args()

    try:
        rust_text, cpp_text = render()
    except SchemaError as error:
        print(f"register schema: {error}", file=sys.stderr)
        return 1

    if args.check:
        stale = False
        for path, expected in ((RUST_OUT, rust_text), (CPP_OUT, cpp_text)):
            actual = path.read_text(encoding="utf-8") if path.exists() else ""
            if actual != expected:
                print(f"register schema: {path.relative_to(ROOT)} is stale", file=sys.stderr)
                stale = True
        if stale:
            return 1
        print("register schema: generated files match register_schema.toml")
        return 0

    RUST_OUT.parent.mkdir(parents=True, exist_ok=True)
    CPP_OUT.parent.mkdir(parents=True, exist_ok=True)
    RUST_OUT.write_text(rust_text, encoding="utf-8")
    CPP_OUT.write_text(cpp_text, encoding="utf-8")
    print(f"register schema: wrote {RUST_OUT.relative_to(ROOT)} and {CPP_OUT.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())

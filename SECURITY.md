# Security policy

## Reporting a vulnerability

Report suspected vulnerabilities privately to the maintainers before opening
a public issue. Include the affected crate, a minimal reproduction, and the
toolchain version. Do not include real key material, device credentials, or
proprietary firmware in a report.

## Scope

In scope: memory-safety issues in the MMIO or C ABI boundaries, handle or
generation confusion, descriptor validation bypasses, frame-parser panics,
sequence or failover logic errors, and secret-retention defects.

Out of scope for this scaffold: physical side-channel or fault-injection
attacks, silicon errata, and the cryptographic strength of the simulated
engine (it is explicitly non-cryptographic).

## Handling of secrets

- Shared I/O is host-visible and must never contain secrets.
- Key material belongs in the key vault or `SecretBytes`; `Debug` output is
  redacted and buffers zeroize on drop.
- Error `detail` values are diagnostic and must not encode secret bytes.

## Supported versions

Version 0.1.x of the crates in this workspace is the supported line while the
ABI is version 1.

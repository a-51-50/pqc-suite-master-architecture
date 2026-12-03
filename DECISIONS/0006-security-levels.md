# ADR 0006 — Do not overstate security levels

Status: accepted
Date: 2026-12-03

## Context

ML-DSA-65 is NIST category 3. SLH-DSA-SHA2-128s is category 1. The DKG Merkle
root uses SHA-256, which gives 128-bit collision resistance. A PQC signature
does not upgrade the hash commitment it signs.

## Decision

- Default profile: ML-DSA-65.
- Archival profile: SLH-DSA-128s, used for rare evidence bundles rather than
  every content fingerprint.
- Document that the overall content commitment is 128-bit due to the DKG
  SHA-256 Merkle root, even when ML-DSA-65 is used.
- If a future DKG version supports SHA-384/SHA-512 roots, revisit the profile
  pairing.
- Do not claim FIPS 140-3 validation; claim FIPS 204/205 algorithm compliance
  only.

## Consequences

- Security claims stay defensible.
- SLH-DSA signing latency is isolated to archival workflows.
- A future category-3 hash-based profile (e.g. SLH-DSA-192s) remains an option,
  at a significant size and CPU cost.

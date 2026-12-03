# ADR 0003 — PQC key binding is mandatory

Status: accepted
Date: 2026-12-03

## Context

A self-contained PQC proof with an embedded public key proves only that someone
possessed that key. DKG authorship is a secp256k1 wallet identity. Without a
binding, an attacker can create a valid signature under their own key and claim
any content.

## Decision

- v0.1 uses an explicit `TrustStore` entry keyed by `authorAddress + keyId` with
  profile, public key, validity window and `revoked` flag.
- Verification requires a matching active binding by default.
- Integrity-only verification requires an explicit `--allow-unbound` flag and is
  not suitable for evidence.
- The next step is a `PqcKeyBinding` Knowledge Asset or transparency-log entry
  signed by the DKG author wallet, containing the key ID, public-key hash,
  profile, validity and revocation reference.
- Key rotation creates a new binding with a new key ID; old proofs remain
  verifiable under the old binding until its validity/revocation policy says
  otherwise.

## Consequences

- A valid ML-DSA signature alone is reported as integrity-valid but not
  authorship-bound.
- Operators must manage trust-store distribution and revocation.
- The future DKG key-binding record makes the trust store optional for public
  verification.

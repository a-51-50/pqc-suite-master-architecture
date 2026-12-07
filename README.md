# OriginTrail & Umanitek PQC Hardening Suite — Master Architecture

This repository is the architecture, threat-model and conformance layer for
**three separate projects**, not a monorepo and not a merged crate. The
projects live in sibling folders and are intentionally independent:

| Project | Folder | Runtime role |
|---|---|---|
| `pqc-suite-doctor` | this folder | Architecture docs + conformance checker |
| `pqc-dkg-signer` | `../SPEC pqc-dkg-signer — Hibridni PQC omotač za OriginTrail Knowledge Assets` | DKG-native PQC seal attestations |
| `pqc-tls-proxy-connector` | `../SPEC pqc-tls-proxy-connector — Fail-Closed Hibridni TLS 1.3 & DKG Konektor` | Fail-closed hybrid TLS 1.3 reverse proxy |

The original handoff markdown files are retained as historical inputs. The new
`ARCHITECTURE.md`, `THREAT_MODEL.md`, `INTEGRATION_CONTRACT.md`, `TEST_MATRIX.md`,
`OPERATIONS.md`, `WORKLOG.md`, `RELEASE_NOTES.md` and `DECISIONS/` documents are
the normative contract. `WORKLOG.md` is the narrative "what was done / what is
blocked" log; `RELEASE_NOTES.md` is the current handoff snapshot.

## Why the original handoff needed correction

The first draft treated DKG as a JSON-LD blob and the proxy as a single
`POST /dkg/publish` call. DKG V10 is different:

- a Knowledge Asset is RDF quads with a canonical n-quads Merkle root;
- `finalize` returns `merkleRoot` and `eip712Digest`;
- the author is an EIP-712 secp256k1 wallet;
- publishing is `create -> write -> finalize -> share -> publish` under
  `/api/knowledge-assets/...`, with bearer auth and async jobs.

The corrected design therefore:

- signs the **DKG seal digest**, not arbitrary JSON-LD;
- keeps DKG's existing EIP-712 secp256k1 attestation as the classical half and
  adds a detached ML-DSA-65 co-signature;
- binds the PQC key to the DKG author through a trust store / key-binding record;
- puts the detached proof in a companion evidence bundle, not inside the root it
  signs;
- keeps the TLS proxy separate from the DKG publisher and the existing MCP
  server.

## Quick check

```powershell
# from this folder: fmt, clippy, all tests and the doctor
.\scripts\verify.ps1

# include the slow SLH-DSA-128s test
.\scripts\verify.ps1 -Slow
```

The doctor alone:

```powershell
cargo run -- --root .. --run-tests
```

The doctor verifies that the three folders exist, that the signer and proxy are
separate packages, that the expected security markers are present, and
optionally runs both test suites.

```powershell
# include the slow SLH-DSA-128s test
cargo run -- --root .. --run-tests --slow
```

## Project boundaries

- **Master project:** no runtime cryptography. It owns the threat model, the
  integration contract, the test matrix, ADRs and the doctor.
- **Signer:** a library + CLI. It never holds a DKG wallet key and never writes
  DKG data. It signs a finalize response and returns a detached proof.
- **Proxy:** a transport/auth edge. It does not sign Knowledge Assets, does not
  reimplement MCP tools, and does not orchestrate the DKG publish lifecycle.

This separation is checked by `separation.signer-no-proxy` and
`separation.proxy-no-signer` in the doctor.

## What is covered

- Post-quantum content authenticity for DKG Knowledge Assets via ML-DSA-65
  (FIPS 204), with optional SLH-DSA-128s (FIPS 205).
- Hybrid TLS 1.3 key exchange with `X25519MLKEM768` (RFC 10024), strict
  fail-closed behavior, and negotiated-group verification.
- A private-PKI ML-DSA certificate policy (`--require-pqc-cert`), tested with a
  generated ML-DSA-65 certificate and key.
- Key binding, rotation, revocation, expiry and replay context in the proof.
- Detached proof placement compatible with DKG V10 without a hard fork.
- Detached RFC 3161 timestamps over exact bundle bytes, with optional OpenSSL
  CMS/TSA-chain verification, and portable evidence packs with SHA-256 manifests
  and end-to-end pack verification.
- Companion KA create/write/finalize/share and VM publish validated on Base
  Sepolia; two KAs were minted and independently checked on-chain. A second
  local node synced and cross-verified them.

## What is not covered

- On-chain PQC wallet signatures and NFT ownership (still secp256k1).
- DKG node-to-node libp2p transport.
- Encryption of data at rest.
- HSM/OS keystore integration; the signer uses an encrypted key file with
  passphrase rotation.
- A new MCP tool surface; use `@origintrail-official/dkg-mcp`.
- FIPS 140-3 module validation. The Rust crates implement FIPS 204/205
  algorithms; they are not a validated module.

See `THREAT_MODEL.md` for the residual-risk register and `TEST_MATRIX.md` for
the verification status.

# Release notes — PQC hardening suite 0.1.6

Release date: 2026-12-07
Status: source release; handoff-review remediation complete, single-node and
two-node Base Sepolia verification complete, wide-area multi-host/HSM/FIPS
work pending.

## Projects

| Project | Repository | Version |
|---|---|---|
| Master architecture + doctor | `a-51-50/pqc-suite-master-architecture` | 0.1.6 |
| DKG PQC signer | `a-51-50/pqc-dkg-signer` | 0.1.6 |
| TLS 1.3 proxy connector | `a-51-50/pqc-tls-proxy-connector` | 0.1.4 |

The three projects stay separate: no workspace, no path dependency and
`publish = false`.

## 0.1.6

Low-priority review sweep.

- Signer: IRI validation before SPARQL interpolation, checked ABI offset
  arithmetic, test-key labeling and real repository metadata.
- Proxy: outer certificate signature algorithm check for `--require-pqc-cert`,
  upstream URL credential rejection, SSE transport-warning header and
  `panic = "abort"` in the release profile.

## 0.1.5

Handoff-review remediation release.

- Signer: case-insensitive `_meta` fallback, key-binding chain scope, separate
  on-chain event author, latest-revocation selection, and an audit gate in
  `verify.ps1`/CI.
- Proxy: authentication before the shared rate limit with a separate failure
  bucket, dot-segment path rejection, mTLS graceful drain, and
  `UPSTREAM_RESPONSE_TOO_LARGE`.
- Master docs reconciled with live status; integration contract now names
  keccak256, not SHA-256.

## 0.1.4

- Signer: `bundle-verify-online --verify-seal` recomputes the DKG V10 Merkle
  root and verifies the EIP-712 author attestation in the same run, with
  `--author-r/--author-vs` for replicas and repeatable `--private-root`.
- Added a CLI integration test that drives the real binary against a mock DKG
  binding, revocation and quad endpoint.
- Proxy unchanged at 0.1.2.

## 0.1.3

- Master: `scripts/verify.ps1` now works under Windows PowerShell 5.1, and
  `-Soak` includes the 30 s proxy soak in the release gate.
- Signer: upgraded `k256` to 0.14 (`crypto-bigint` 0.7.11) for
  RUSTSEC-2026-0387, disabled the test-only `pqcrypto-mldsa` AVX2/NEON features
  for RUSTSEC-2026-0586, added `.cargo/audit.toml` and deterministic high-S
  rejection tests.
- Proxy unchanged at 0.1.2.

## Included

- Detached ML-DSA-65 / optional SLH-DSA-128s seal proofs for DKG V10 Knowledge
  Assets, plus wallet-signed key bindings, revocation and rotation.
- Independent DKG V10 root/author verification and a mock-tested plain JSON-RPC
  on-chain verifier.
- Encrypted key files, passphrase rekey and Windows DPAPI protection.
- Printable HTML evidence reports and portable evidence packs with exact bundle
  bytes, SHA-256 manifests and an optional detached PQC manifest signature.
- RFC 3161 timestamp request/verification with nonce/imprint binding and optional
  OpenSSL CMS/TSA-chain verification.
- Strict TLS 1.3 hybrid proxy with SPKI pinning, ML-DSA certificate policy,
  HTTP/2, SSE streaming/backpressure, audit/metrics, rate limits and graceful
  shutdown.
- Optional mTLS with CA/CRL verification and CA/CRL hot reload.
- Doctor, test matrix, operations runbook, ADRs and a central work log.

## Verification snapshot

| Check | Result |
|---|---|
| Signer tests | 90 default / 93 with SLH-DSA |
| Proxy tests | 32 active / 1 ignored soak |
| Master doctor | 76/76 |
| Clippy `-D warnings` | clean in all three projects |
| Cargo audit | 0 vulnerabilities (one dev-only advisory documented) |
| OpenSSL 3.5.5 RFC 3161 interop | pass |
| mTLS CRL hot reload | pass |
| SSE backpressure soak | pass (64 MiB stream, 16 MiB bound) |
| Windows DPAPI | pass (protect/sign/tamper/export) |
| Live Base Sepolia node + 2 VM mints | pass (chain 84532) |
| Live DKG Merkle root + EIP-712 author | pass |
| Live on-chain root/owner/created event | pass |
| Live FreeTSA RFC 3161 + CMS/TSA chain | pass |
| Full live PQC bundle + signed pack | pass |
| Two-node DKG sync + replica verification | pass (bidirectional; author R/VS external) |
| Second live publisher + PQC pack | pass (node2 on Base Sepolia, FreeTSA verified) |

Run the complete local check with:

```powershell
.\scripts\verify.ps1
# include the slow SLH-DSA suite:
.\scripts\verify.ps1 -Slow
# include the slow suite and the 30 s proxy soak:
.\scripts\verify.ps1 -Slow -Soak
# also run cargo audit (requires cargo install cargo-audit --locked):
.\scripts\verify.ps1 -Slow -Soak -Audit
```

## External blockers

These are intentionally not claimed as complete:

- Wide-area/multi-host DKG V10 deployment (two local nodes sync and verify; both
  run on one machine).
- PKCS#11/HSM integration with a PQC-capable token.
- FIPS 140-3 module validation.

Signed PDF/PAdES is out of scope for this release: PAdES is CMS/RSA/ECDSA
oriented. The supported evidence format is the RFC 3161 timestamp, printable
HTML report and signed evidence pack.

## Security notes

- This is not a FIPS 140-3 validated module.
- DPAPI is user-scoped at-rest protection, not a hardware boundary.
- The pack manifest is unsigned by default; use `--key` to sign it.
- Timestamp CMS/TSA-chain verification requires `--tsa-ca` and OpenSSL.
- Never publish a key file, DPAPI blob, bearer token or TSA credential.

See `WORKLOG.md`, `TEST_MATRIX.md`, `OPERATIONS.md` and each project's
`SECURITY.md` for the detailed status and limits.

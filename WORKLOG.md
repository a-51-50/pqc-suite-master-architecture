# Work log and status

This is the single narrative record of what was built, how it was verified, and
what remains. `TEST_MATRIX.md` is the pass/fail contract, `DECISIONS/` holds the
architecture decisions, and `OPERATIONS.md` holds the operator procedures. This
file answers the simpler question: **what has actually been done?**

Update this file whenever a meaningful feature, test, or blocker changes. Keep
the snapshot table and the verification table current, then append a dated entry.

## Snapshot

| Project | Branch | Latest commit | Commits | Verification |
|---|---|---|---|---|
| `pqc-dkg-signer` | `main` | `9388343` (v0.1.6) | 112 | 90 tests default, 93 with `slh-dsa-128s` |
| `pqc-tls-proxy-connector` | `main` | `c2f4328` (v0.1.4) | 62 | 32 active tests + 1 ignored soak |
| `pqc-suite-master-architecture` | `main` | `24b0e53` (v0.1.6) | 96 | doctor 76/76 |

*SHAs are the tagged release commits; post-release documentation commits may
follow on `main`. Tags: `v0.1.0`–`v0.1.6`. Signer and master are at 0.1.6; the
proxy is at 0.1.4.*

## Paused here — next session

Paused on 2026-12-07 after the 0.1.6 low-sweep release. All review findings are
closed; the remaining work is `HANDOFF.md`, the final independent re-review,
and the external team items.

Next recommended, in order:

1. Close the handoff blockers: H1, H2/H3, H4, M6/M7, then a final re-review.
2. Proxy hardening: mTLS graceful drain, rate-limit ordering and path allowlist.
3. **PKCS#11 / HSM** — Windows DPAPI is done; a PQC-capable token is still
   needed for the hardware boundary.
4. External items only when resources exist: wide-area multi-host DKG and FIPS
   validation.
5. Signed PDF/PAdES remains deliberately out of scope; RFC 3161, the HTML report
   and the signed evidence pack are the current evidence format.

All three repositories are independent, marked `publish = false`, and have no
path dependency on each other. `OpenDKG`/`OpenDKG-Desktop` and the blackbox node
on `127.0.0.1:9320` were not modified.

## What is completed

### Master architecture

- Three separate projects with a documented boundary: master docs/doctor,
  signer runtime, proxy runtime. The doctor enforces the separation and
  `publish = false`.
- `ARCHITECTURE.md`, `THREAT_MODEL.md`, `INTEGRATION_CONTRACT.md`,
  `OPERATIONS.md`, `SECURITY.md`, `TEST_MATRIX.md` and ADRs 0001-0008.
- ADR 0008 records RFC 3161 and evidence-pack decisions, including why the
  timestamp is detached and why CMS verification is delegated to OpenSSL.
- `pqc-suite-doctor` checks the file layout, security markers, docs, Rust
  manifests, fuzz harness, mTLS/CRL code, pack/timestamp code and separation.
  With `--run-tests` it runs both Rust test suites. Current result: 76/76.
- The doctor is the pre-handoff gate; the test matrix is the status contract.

### `pqc-dkg-signer`

**Core proof**

- ML-DSA-65 (FIPS 204) by default; optional SLH-DSA-128s (FIPS 205) feature.
- Signs a normalized DKG V10 finalize response into a detached
  `PqcSealAttestation` covering the DKG Merkle root, EIP-712 digest, author,
  chain, KAv10 address, context graph, KA name, `reservedKaId`, scheme version,
  profile, key ID, public key, timestamps, nonce and domain.
- The PQC proof is deliberately outside the DKG data Merkle root and outside the
  EIP-712 author attestation. DKG keeps its classical wallet identity.
- Canonical signing bytes, profile policy, expiry/skew checks, deterministic
  nonce support and fail-closed verification.

**Keys and trust**

- Encrypted key file: Argon2id (64 MiB, 3 iterations, 1 lane) + AES-256-GCM,
  authenticated header, Unix `0600` from creation, 1 MiB input cap.
- `key-rekey` rotates the passphrase without changing the key or key ID, rejects
  the same normalized source/destination, and reloads the new file before
  returning.
- Windows DPAPI protection: `key-protect` replaces the passphrase with the
  current user's DPAPI, `sign`/`bundle-pack` detect the format and need no
  passphrase, and `key-unprotect` exports back to a passphrase file. The public
  header stays readable for `key-id`; the private key and a duplicate header are
  protected. DPAPI is user-scoped at-rest protection, not an HSM. The DPAPI FFI
  is the only `unsafe` module; the rest of the crate denies unsafe code.
- Wallet-signed `DkgPqcKeyBinding` with a dedicated EIP-712 domain, create/sign/
  verify/trust/quads/publish/fetch flows.
- Wallet-signed `DkgPqcKeyRevocation`; revocation is effective from `revokedAt`,
  so earlier proofs remain historically valid.
- Rotation plan/apply: new binding plus old revocation, both wallet signatures
  required, same author/chain, different key IDs, atomic trust-cache update.
- Local trust store is a cache; `bindingSha256` / `revocationSha256` pinning.

**Independent DKG verification**

- Recomputes the DKG V10 structured Merkle root from quads, including public/
  private subtree construction and duplicate/order rules.
- Recovers the DKG author from the compact EIP-712 `(r, vs)` signature and
  verifies `KnowledgeAssetsLifecycle` typed data.
- Fetches SWM quads and `_meta` seal signature through the proxy; optional
  private subtree roots.

**On-chain verification**

- Plain EVM JSON-RPC only: `eth_chainId`, `getMerkleRoots`, `ownerOf`,
  `eth_getLogs`.
- Checks root, NFT owner and replays `KnowledgeAssetCreated`; verified live on
  Base Sepolia for two KAs, with mock JSON-RPC tests covering malformed and
  edge-case responses.

**Evidence artifacts**

- Evidence bundle with embedded seal, proof, key binding and trust snapshot.
- Printable escaped HTML report.
- Portable evidence pack: exact input `bundle.json` bytes, derived JSON, report,
  optional trust snapshot, optional RFC 3161 reply/metadata, SHA-256 manifest.
- Optional detached PQC signature over the exact manifest bytes
  (`manifest.sig.json`), with the signing key required to match the bundle proof
  key.
- `bundle-pack-verify`: schema/path safety, duplicate rejection, symlink
  rejection, streamed file hashes/sizes, canonical bundle hash, bundle
  proof/trust policy, timestamp binding and optional manifest signature.

**RFC 3161**

- Minimal DER `TimeStampReq` builder: SHA-256 imprint, 64-bit nonce,
  `certReq = TRUE`.
- DER `TimeStampResp` parser: PKI status, CMS `SignedData`, encapsulated
  `TSTInfo`, policy, serial, `genTime`, nonce.
- Requires granted status, token presence, matching imprint and matching nonce.
- HTTPS-only except loopback test servers; no proxy mTLS identity on TSA
  traffic; no redirects; URL credentials rejected; replies streamed and capped at
  4 MiB.
- `bundle-timestamp` writes the raw `.tsr` and metadata JSON.
- `bundle-timestamp-verify` cross-checks metadata hashes; `--tsa-ca` delegates
  full CMS token and TSA-chain verification to `openssl ts -verify`.
- Real OpenSSL interoperability test: our request is accepted by `openssl ts
  -reply`, our parser accepts the real CMS token, and `openssl ts -verify`
  accepts the result.

**DKG companion publishing**

- Companion KA lifecycle through the local PQC TLS proxy:
  create -> write -> finalize -> share, plus optional async publisher polling.

**Signer tests**

- NIST ACVP ML-DSA-65 keyGen/sigGen/sigVer vectors (filtered official vectors).
- NIST ACVP SLH-DSA-SHA2-128s keyGen/sigVer under the feature.
- RustCrypto `ml-dsa` and PQClean C interop in both directions.
- Tamper/key-substitution/expiry/revocation/trust-store failures.
- mTLS proxy client handshake over `X25519MLKEM768`.
- DKG lifecycle mock, async job polling, evidence bundle/report/pack/timestamp,
  OpenSSL TSA interop, key rekey and file limits.
- cargo-fuzz targets for proof JSON, evidence bundles, Merkle terms, key
  bindings/revocations and RFC 3161 replies.

### `pqc-tls-proxy-connector`

**Transport**

- Strict TLS 1.3 with `X25519MLKEM768` only by default; no silent fallback.
- Negotiated-group verification and fail-closed error mapping.
- Private CA, optional SPKI pin, `--require-pqc-cert` ML-DSA certificate policy.
- HTTP/2 ALPN with HTTP/1.1 fallback; SSE pass-through without EOF buffering.

**mTLS**

- Separate mTLS listener replacing the plaintext listener; no silent fallback.
- Client CA verification, CA-signed CRL revocation, no session resumption.
- Per-client identity is `cert:<SHA-256>`; per-client rate limits use that key.
- Hot reload of client CA/CRL via `--client-material-reload-secs`: SHA-256
  fingerprints, atomic verifier swap, fail-closed on parse/build failure. CRL
  rotation and same-subject CA renewal need no restart; a CA subject change still
  needs one because root hints are fixed.

**HTTP edge**

- Bearer token comparison in constant time; auth headers stripped and injected
  upstream.
- Path allowlist, request/response byte limits, timeout, global and per-client
  token buckets.
- Audit events and Prometheus-style metrics; `/health` and `/metrics` are local.
- Graceful shutdown drains active connections.
- SSE pass-through marked `X-PQC-STREAM: sse`; slow-SSE test proves the first
  event is forwarded before upstream EOF, and a 64 MiB paused-reader soak proves
  upstream backpressure instead of full buffering.
- 32-request concurrency test and an opt-in soak with metric consistency.

**Proxy tests**

- Real TLS 1.3 servers with generated CA/leaf certificates.
- Strict/WireGuard-style group rejection, ML-DSA certificate policy, SPKI pins,
  untrusted upstream mapping, HTTP/2, SSE timing, body limits, auth, rate limits,
  mTLS acceptance/anonymous rejection, CRL rejection, CRL hot reload and soak.

### Cross-project verification already exercised

- Local DKG V10 SWM: published and fetched an 8-quad key-binding KA and a 6-quad
  revocation KA; `bundle-verify-online` passed and preserved historical validity
  for a revocation dated after the proof.
- Local DKG companion KA create/write/finalize/share and reverse proxy lifecycle.
- Mock EVM JSON-RPC root/owner/created-event checks.
- OpenSSL 3.5.5 RFC 3161 request/token/chain interop.
- Proxy CRL hot reload with two client certificates: revoked one rejected, valid
  one retained, no restart.

## Verification commands

Windows needs NASM on `PATH` for clean `aws-lc-rs` builds:

```powershell
$env:PATH = 'C:\Program Files\NASM;' + $env:PATH
```

Signer:

```powershell
cd "..\SPEC pqc-dkg-signer — Hibridni PQC omotač za OriginTrail Knowledge Assets"
cargo test
cargo test --features slh-dsa-128s
cargo clippy --all-targets -- -D warnings
```

Proxy:

```powershell
cd "..\SPEC pqc-tls-proxy-connector — Fail-Closed Hibridni TLS 1.3 & DKG Konektor"
cargo test
$env:PQC_PROXY_SOAK_SECS = "60"
$env:PQC_PROXY_SOAK_WORKERS = "4"
cargo test --test tls_policy soak_proxy_requests -- --ignored
cargo clippy --all-targets -- -D warnings
```

Master doctor:

```powershell
cd "..\OriginTrail & Umanitek PQC Hardening Suite - Master Architecture"
cargo run -- --root .. --run-tests
```

## Base Sepolia testnet setup (2026-12-05)

A fresh DKG home was initialized without touching the blackbox node or the mock
home:

- `DKG_HOME`: `F:\AI-Storage\dkg\pqc-testnet-home` (outside the repos)
- network: DKG V10 Base Testnet, RPC `https://sepolia.base.org`,
  chain `base:84532`, hub `0xC056e67Da4F51377Ad1B01f50F655fFdcCD809F6`
- API port `19201`, auth enabled, auto-update disabled
- wallets:
  - admin `0x859072BC1B7F39649B35922a392D6E0ed3BD044A`
  - primary `0xc2F9478f1F7d6eE2fa2bA21430B0b5B1500c6453`
  - pool #2 `0xe1564127BC48c52C2FA51ec3ab40707cC85025dD`
  - pool #3 `0xC8e6575EC7e4cb3f93807382D6e769b96da11a4B`

Faucet result: 3 × 1000 TRAC, 0 ETH from the DKG faucet because its gas wallet was
short. A no-account VibeKast faucet then sent 0.0001 Base Sepolia ETH to the
primary wallet, which was enough for two publishes.

Live results:

- `pqc-live-20261205-1`: UAL
  `did:dkg:base:84532/0xc2f9478f1f7d6ee2fa2ba21430b0b5b1500c6453/0`,
  tx `0x06ed748541e0375ea0be38a3196f6652371fc63810f8e26eec05699693700613`,
  block `67804934`, root `0x0a4a2551...926a1e`.
- `pqc-live-sign-20261205`: UAL
  `did:dkg:base:84532/0xc2f9478f1f7d6ee2fa2ba21430b0b5b1500c6453/1`,
  tx `0x5250117cf4dff568b8003a3e4680eedbfd619e6bb4ef7ae93f689a96836d9089`,
  block `67819610`, same root.
- Independent DKG verifier: Merkle root valid, EIP-712 digest
  `0xf064d0d4...04f094` matched, author signature recovered the expected
  `0xc2f9478f...c6453`.
- Live on-chain verifier: chain ID, `getMerkleRoots` tuple array, `ownerOf` and
  `KnowledgeAssetCreated` all matched for both KAs on Base Sepolia.
- PQC evidence: ML-DSA-65 proof over the live seal, trust store, valid bundle,
  printable report, signed pack manifest, and a FreeTSA RFC 3161 timestamp whose
  CMS/TSA chain verified with the FreeTSA CA bundle.

Live-test findings fixed in the signer: `getMerkleRoots` returns
`(publisher, root, timestamp)[]`, `KnowledgeAssetCreated` stores the root in the
second ABI head slot, public RPC `eth_getLogs` needs 200-block chunks, `_meta`
subjects preserve the checksummed author casing, and the packed `reservedKaId`
(not the UAL suffix) is what the EIP-712 digest signs.

## Multi-node sync (2026-12-05)

A second local DKG V10 node was initialized at
`F:\AI-Storage\dkg\pqc-testnet-home-2` (API `19202`, fixed P2P `19302`, fresh
peer identity, unfunded edge wallets). Both nodes run the testnet network with
`lanAddressesEnabled` and fixed P2P ports; node2 dialed node1 over loopback and
both directions opened direct connections.

- Node2 initially synced read-only with zero ETH/TRAC; it stored both live KAs'
  VM assertion graphs (`_verifiable_memory/<author>/0` and `/1`), but not the
  publisher `_meta` seal or KA lifecycle metadata. DKG sync deliberately
  excludes those control graphs, so a replica cannot resolve the UAL locally.
- Cross-node verification (node1 -> node2): quads from node2 plus
  `authorAttestationR/VS` from node1's `_meta` recomputed root
  `0x0a4a2551...926a1e`, digest `0xf064d0d4...04f094`, and the expected author.
- Signer change: `dkg-verify-online` now falls back to the seal-derived
  `_verifiable_memory/{author}/{number}` graph when the replica's metadata
  endpoint has no KA record.
- Node2 was then funded (4 x 1000 TRAC from the DKG faucet, 0.0001 ETH from
  VibeKast) and published its own KA: UAL
  `did:dkg:base:84532/0x54921fbeeaae7256aca1abcd6777ec5afdc37ee4/0`,
  tx `0xdb75afebb2838371bd1f82499f640b52db5141ea98e60998403b431eae767b93`,
  block `67865027`, root `0x4507f394...afa4`, digest `0xa282bb21...24fc`.
  On-chain root, owner and `KnowledgeAssetCreated` all matched.
- Node2 verified its own seal end-to-end; node1 synced the new VM graph and
  cross-verified it using node2's author R/VS.
- Node2 also produced a full PQC evidence bundle (ML-DSA-65), printable
  report, signed pack and FreeTSA RFC 3161 timestamp
  (`2026-12-05T18:27:29Z`) with CMS/TSA verification.
- The seal's `kav10Address` must be the lifecycle EIP-712 contract
  (`0x835F...`), not the storage contract; this caused a digest mismatch until
  corrected and is now documented.

## Remaining and blocked

| Item | Status | Why / next step |
|---|---|---|
| Live remote / multi-node DKG | PARTIAL | Two local nodes sync, publish and cross-verify; wide-area multi-host deployment still needs infrastructure. |
| HSM / PKCS#11 / OS keystore | PARTIAL | Windows DPAPI is implemented and tested. PKCS#11/HSM still needs a PQC-capable token; the encrypted key file remains the portable boundary. |
| Signed PDF / PAdES | NOT IMPLEMENTED | PAdES is CMS/RSA/ECDSA-oriented; RFC 3161 + HTML report + signed pack is the current evidence format. |
| Pure-Rust CMS verification | NOT IMPLEMENTED | Deliberately delegated to `openssl ts -verify` with `--tsa-ca`; a full CMS/PKI parser is a separate project. |
| FIPS 140-3 validation | NOT CLAIMED | Implemented algorithms are FIPS 204/205, but this is not a validated module. |
| mTLS CA subject change without restart | LIMITED | Root hints are fixed at startup; CRL rotation and same-subject CA renewal are hot. |
| DKG root/author re-check in `bundle-verify-online` | PASS | `--verify-seal` recomputes the V10 root and author attestation; the on-chain root/owner check remains a separate command. |

## Chronological log

### 2026-12-04

- Added mTLS client CRL rejection and tested a revoked client certificate.
- Added the portable evidence pack with raw bundle bytes and SHA-256 manifest.
- Added the RFC 3161 client, reply parser and `bundle-timestamp` /
  `bundle-timestamp-verify`.
- Added timestamp binding to the pack and `bundle-pack-verify`.
- Added real OpenSSL `ts` request/token interoperability.
- Added OpenSSL CMS/TSA-chain verification via `--tsa-ca`.
- Hardened TSA traffic: no redirects, no URL credentials, streamed 4 MiB cap,
  strict reply media type; added the `timestamp_reply` fuzz target.
- Added passphrase rekey, same-path normalization, 0600 creation and 1 MiB key
  file cap.
- Added ADR 0008 and signed the pack manifest with the author key.
- Fixed clippy `-D warnings` warnings across all three repositories.

### 2026-12-05

- Added a slow-SSE timing test proving events are forwarded before upstream EOF.
- Added mTLS CA/CRL hot reload with SHA-256 change detection, atomic verifier
  swap, fail-closed reload errors and a two-client revocation test.
- Added Windows DPAPI key protection (`key-protect`/`key-unprotect`), DPAPI
  signing without a passphrase, tamper/export tests and an isolated FFI module.
- Added a 64 MiB paused-reader SSE backpressure soak that bounds upstream
  buffering and drains the rest after resuming.
- Added `CHANGELOG.md` to both runtime projects, `RELEASE_NOTES.md`, a
  `scripts/verify.ps1` full-check script and reproducible CI (`--locked`, NASM
  on Windows).
- Initialized a fresh Base Sepolia testnet node, funded it through a no-account
  faucet, minted two KAs, verified their DKG root/author and live on-chain
  root/owner/created event, then built and verified a PQC bundle, signed pack and
  FreeTSA RFC 3161 timestamp.
- Fixed the live findings: `getMerkleRoots` tuple array, created-event ABI head,
  200-block log chunks, `_meta` author casing, packed `reservedKaId`, direct DKG
  bearer auth and VM assertion graph scoping.
- Added regression tests for the live findings: multi-root tuple decoding,
  200-block `eth_getLogs` chunk ranges, checksummed `_meta` subject casing and
  direct DKG `Authorization: Bearer` without proxy-token leakage (81 default /
  84 SLH-DSA tests).
- Stood up a second local DKG V10 node; it synced both live KAs' VM graphs,
  published its own KA, and both nodes cross-verified each other's seals. Added
  the seal-derived VM-graph fallback for replicas without KA metadata (82
  default / 85 SLH-DSA tests) and produced a second full live PQC pack.
- Fixed `scripts/verify.ps1` for Windows PowerShell 5.1 (cargo stderr no longer
  aborts the gate) and added `-Soak`; the full `-Slow -Soak` gate passes with
  76/76 checks.
- Ran `cargo audit`: upgraded `k256` to 0.14 (`crypto-bigint` 0.7.11) for
  RUSTSEC-2026-0387, disabled the test-only `pqcrypto-mldsa` AVX2/NEON features
  for RUSTSEC-2026-0586, and added high-S rejection tests (84 default / 87
  SLH-DSA).
- Closed the `bundle-verify-online` root/author gap: `--verify-seal` now
  recomputes the V10 root and author attestation, with a CLI integration test
  against a mock DKG (87 default / 90 SLH-DSA).
- Built and smoke-tested release binaries with LTO/`panic=abort`; release
  `dkg-verify` and `dkg-verify-onchain` passed against live node2 data and
  Base Sepolia.
- Updated the test matrix, operations, security docs and doctor markers.

### 2026-12-07

- Independent read-only review found handoff blockers. Fixed the `_meta`
  case-insensitive fallback in the default `bundle-verify-online --verify-seal`
  path, corrected the integration contract to keccak256, and reconciled the
  master status documents with the live Base Sepolia evidence.
- Enforced key-binding `chainId` against the seal, separated the on-chain event
  author from the NFT owner, and selected the latest signed revocation.
- Added `verify.ps1 -Audit` and CI audit jobs. Hardened the proxy: authentication
  before the shared rate limit with a separate failure bucket, dot-segment path
  rejection, mTLS graceful drain and `UPSTREAM_RESPONSE_TOO_LARGE`.
- Released signer/master 0.1.5 and proxy 0.1.3. Tests: signer 89 default / 92
  SLH-DSA, proxy 32 active + soak, doctor 76/76, cargo audit clean.

### 2026-12-07 (low sweep)

- Signer: IRI validation before SPARQL interpolation, checked ABI offset
  arithmetic, test-key labeling and real repository metadata.
- Proxy: outer certificate signature algorithm check for `--require-pqc-cert`,
  upstream credential rejection, SSE transport-warning header and
  `panic = "abort"` in the release profile.
- Released signer/master 0.1.6 and proxy 0.1.4. Tests: signer 90 default / 93
  SLH-DSA, proxy 32 active + soak, doctor 76/76.

## Documentation map

| Question | File |
|---|---|
| What is the architecture and boundary? | `ARCHITECTURE.md` |
| What is the threat model? | `THREAT_MODEL.md` |
| What is the DKG integration contract? | `INTEGRATION_CONTRACT.md` |
| What is verified, blocked or next? | `TEST_MATRIX.md`, `WORKLOG.md`, `RELEASE_NOTES.md` |
| How does an operator run it? | `OPERATIONS.md` |
| How do I run every local check? | `scripts/verify.ps1` |
| Why was a design chosen? | `DECISIONS/0001`-`0008` |
| How do I use the signer CLI? | signer `README.md` |
| How do I configure the proxy? | proxy `README.md`, `config.example.toml` |
| What are the security limits? | each repo's `SECURITY.md` |

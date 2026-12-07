# Test matrix

Status as of the v0.1 implementation. `PASS` means covered by an executable
test in this repository; `NEXT` means required before production.

## 1. Master / conformance

| Check | Status |
|---|---|
| Three project folders are discoverable | PASS |
| Signer and proxy are separate Cargo packages | PASS |
| No path dependency between signer and proxy | PASS |
| Both projects are `publish = false` | PASS |
| Master docs contain threat model and integration markers | PASS |
| `--run-tests` executes both suites | PASS |
| `--slow` adds SLH-DSA-128s | PASS |

## 2. `pqc-dkg-signer`

| Test | Status |
|---|---|
| Sign + verify ML-DSA-65 happy path | PASS |
| Tampered `merkleRoot` fails | PASS |
| Tampered `eip712Digest` fails | PASS |
| Tampered metadata (`created`) breaks the signature | PASS |
| Profile tamper/downgrade fails | PASS |
| Public-key substitution fails | PASS |
| Wrong author under policy fails | PASS |
| Expired attestation fails | PASS |
| Revoked key fails | PASS |
| Missing trust store fails closed | PASS |
| Explicit integrity-only mode works | PASS |
| Encrypted key file round-trip | PASS |
| Passphrase rekey preserves key ID | PASS |
| Windows DPAPI key protect/unprotect | PASS (Windows; rejected on other platforms) |
| Key file permissions | PASS (Unix 0600; Windows inherits ACL) |
| Oversized key file rejected | PASS |
| Wrong passphrase fails | PASS |
| Key-file tamper fails | PASS |
| Canonical bytes change with metadata | PASS |
| Key ID matches public key | PASS |
| Invalid trust-store key length rejected | PASS |
| `expires <= created` rejected | PASS |
| Invalid seal fields rejected | PASS |
| Proof JSON size is bounded | PASS |
| Trust-store upsert/revoke | PASS |
| Evidence-bundle round-trip | PASS |
| Evidence-bundle data/trust tamper fails | PASS |
| Companion DKG quads generated | PASS |
| Mock DKG lifecycle publish through proxy | PASS |
| HTTPS/mTLS proxy client handshake | PASS (X25519MLKEM768) |
| Async publisher job polling | PASS (mock) |
| Wallet-signed EIP-712 key binding | PASS |
| EIP-712 digest matches ethers v6 vector | PASS |
| Binding signature/author/tamper rejection | PASS |
| Signed revocation and historical validity | PASS |
| DKG binding + revocation fetch | PASS (mock + live Base Sepolia) |
| Bundle embeds and verifies key binding | PASS |
| Binding/trust snapshot mismatch fails | PASS |
| Key-binding publish plan through proxy | PASS (mock) |
| V10 Merkle root recomputation | PASS (live vector + multi-leaf vector) |
| EIP-712 AuthorAttestation digest | PASS (ethers v6 vector) |
| Compact author signature recovery | PASS |
| SWM quads + `_meta` seal fetch | PASS (mock + live Base Sepolia) |
| `_meta` checksum author casing | PASS (regression test) |
| Direct DKG `Authorization: Bearer` | PASS (regression test; no proxy-token leakage) |
| Multi-root `getMerkleRoots` tuple stack | PASS (regression test + live Base Sepolia) |
| 200-block `eth_getLogs` chunking | PASS (regression test + live Base Sepolia) |
| Live KA seal verification | PASS (8-quad wallet-binding KA; live Base Sepolia KA /1) |
| Online SWM graph read on mock chain | PASS (live Base Sepolia); documented mock-chain authority limit |
| SLH-DSA-128s sign/verify | PASS (feature-gated, ~30 s) |
| Merkle order/duplicate invariance | PASS |
| uint256 / reservedKaId boundaries | PASS |
| High-S signature rejection | PASS (wallet + compact author) |
| `k256` / `crypto-bigint` advisory | PASS (k256 0.14, crypto-bigint 0.7.11) |
| `pqcrypto-mldsa` dev advisory | MITIGATED (test-only; AVX2/NEON disabled) |
| `cargo audit` (signer + proxy) | PASS (0 vulnerabilities; unmaintained warnings documented) |
| NIST ACVP ML-DSA-65 vectors | PASS (keyGen, det+random sigGen, sigVer) |
| SLH-DSA ACVP keyGen + sigVer | PASS (feature-gated; sigGen omitted for cost) |
| Cross-implementation ML-DSA-65 (RustCrypto) | PASS (keygen + signatures both directions) |
| PQClean C cross-check | PASS (both signature directions) |
| cargo-fuzz harness (5 targets) | PASS (compiles; nightly runs pending) |
| HSM/OS keystore integration | PARTIAL (Windows DPAPI; PKCS#11/HSM NEXT) |
| Key rotation plan + atomic apply | PASS (wallet signatures still external) |

## 3. `pqc-tls-proxy-connector`

| Test | Status |
|---|---|
| Strict hybrid upstream succeeds | PASS |
| Auth header is stripped and proxy token injected | PASS |
| Strict mode rejects X25519-only upstream | PASS |
| `PQC_HANDSHAKE_REQUIRED` error code | PASS |
| Legacy mode allows X25519 + warning header | PASS |
| Health reports strict mode and group | PASS |
| Client token enforced | PASS |
| mTLS client certificate accepted | PASS (private CA) |
| Anonymous mTLS client rejected | PASS |
| Revoked client certificate rejected | PASS (CA-signed CRL) |
| CRL hot reload without restart | PASS (new handshakes use the reloaded CRL; existing connections keep their session) |
| Global rate limit returns 429 + metric | PASS (token bucket) |
| Per-client rate limit returns 429 + metric | PASS (fingerprint/IP bucket) |
| POST body forwarded to a lifecycle route | PASS |
| Upstream 409 status/body preserved | PASS |
| Non-`/api` paths rejected | PASS |
| Dot-segment / encoded-traversal paths rejected | PASS |
| Oversized request body rejected | PASS |
| Oversized upstream response -> `UPSTREAM_RESPONSE_TOO_LARGE` | PASS |
| Unauthenticated failures use a separate bucket | PASS (code inspection) |
| Matching SPKI pin accepted | PASS |
| Wrong SPKI pin rejected | PASS |
| ML-DSA-65 cert accepted under `--require-pqc-cert` | PASS |
| Classical cert rejected under `--require-pqc-cert` | PASS |
| ML-DSA OID matcher | PASS (unit) |
| Explicit loopback plaintext dev upstream | PASS |
| TLS resumption/0-RTT disabled in code | PASS (inspection) |
| Graceful shutdown with 30 s drain | PASS (plaintext and mTLS listeners) |
| Negotiated group checked | PASS (integration) |
| Rustls fallback CVE pin | PASS (dependency) |
| Upstream certificate failure mapping | PASS (`UPSTREAM_CERT_INVALID`) |
| SSE pass-through + marker/metric | PASS |
| SSE streaming timing without EOF buffering | PASS (mock slow SSE) |
| SSE sustained backpressure soak | PASS (64 MiB paused reader, 16 MiB bound) |
| HTTP/2 upstream via ALPN | PASS (h2 + http/1.1 fallback) |
| DKG async job round-trip | PASS (202 + job status via proxy) |
| Live DKG V10 integration | PASS (Base Sepolia WM/SWM/VM; root + author verified) |
| Load/soak test | PASS (32 concurrent + 60 s/4-worker soak) |
| Audit log + metrics assertions | PASS (optional audit; status/duration/byte counters) |

## 4. Cross-project / end-to-end

| Test | Status |
|---|---|
| DKG finalize -> signer -> companion proof -> verify | PASS (mock + live local node) |
| Companion KA create/write/finalize/share | PASS (mock + live local node) |
| Companion KA SWM fetch | PASS (live local node) |
| Companion KA VM publish | PASS (live Base Sepolia: 2 KAs minted) |
| On-chain companion root + created-event check | PASS (live Base Sepolia + mock) |
| Author-wallet key-binding attestation | PASS (artifact + mock + live DKG fetch) |
| Revocation lookup at verification time | PASS (mock + live DKG fetch) |
| Live DKG key-binding publish/fetch | PASS (local V10 SWM: 8-quad binding, 6-quad revocation) |
| Bundle verification against DKG binding | PASS (live local node) |
| Bundle online seal re-check | PASS (CLI integration test; `--verify-seal`) |
| Independent DKG root + author attestation verifier | PASS (live KA, 8 quads) |
| Online SWM fetch through DKG API | PASS (live Base Sepolia + mock) |
| On-chain KAv10 root / NFT owner check | PASS (live Base Sepolia + mock) |
| `KnowledgeAssetCreated` event replay | PASS (live Base Sepolia + mock `eth_getLogs`) |
| Full live evidence pack (PQC + FreeTSA) | PASS (bundle, signed pack, CMS/TSA verified) |
| Two-node direct LAN sync | PASS (bidirectional; node2 synced both KAs, node1 synced node2's KA) |
| Cross-node seal verification on a replica | PASS (both directions; quads on one node, author R/VS on the other) |
| Second live publisher on Base Sepolia | PASS (node2 mint + on-chain root/owner/created event) |
| Second live PQC pack | PASS (bundle, report, signed pack, FreeTSA CMS/TSA) |
| Publisher `_meta` / KA metadata replication | LIMITATION (excluded from DKG sync; verifier takes R/VS and falls back to the seal-derived VM graph) |
| Evidence report (printable HTML, escaped) | PASS (signed PDF NEXT; RFC 3161 PASS) |
| Portable evidence pack + manifest hashes | PASS |
| RFC 3161 timestamp request + reply binding | PASS (optional OpenSSL CMS verification) |
| OpenSSL `ts` request/token interoperability | PASS (skipped when OpenSSL absent) |
| OpenSSL CMS token + TSA chain verification helper | PASS |
| TSA redirect, URL credential and reply-size rejection | PASS |
| Evidence pack timestamp binding to exact bundle bytes | PASS |
| Full evidence pack manifest/path/hash verification | PASS |
| Detached PQC manifest signature + key binding | PASS |

## 5. Acceptance criteria for v0.1

- Both Rust projects compile on stable Rust and `cargo test` passes.
- Strict TLS mode cannot fall back to a classical group.
- Signer verification is invalid on any metadata, signature, key, author,
  expiry or binding failure.
- Signer and proxy remain independent packages.
- Master doctor exits non-zero if a project is missing, merged, or lacks the
  required security markers.
- Residual risks are documented and visible to operators.

## 6. Commands

```powershell
# master
cargo run -- --root .. --run-tests

# signer
cd "..\SPEC pqc-dkg-signer — Hibridni PQC omotač za OriginTrail Knowledge Assets"
cargo test
cargo test --features slh-dsa-128s

# proxy
cd "..\SPEC pqc-tls-proxy-connector — Fail-Closed Hibridni TLS 1.3 & DKG Konektor"
cargo test
```

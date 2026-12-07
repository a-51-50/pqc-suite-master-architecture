# PQC DKG hardening suite — handoff

This document is the entry point for a team taking over the three repositories.
It states what is proven, what is deliberately out of scope, and what the
receiving team must still decide or operate.

## What this is

A non-invasive post-quantum evidence layer and transport hardening around
OriginTrail DKG V10:

- detached ML-DSA-65 (FIPS 204) or optional SLH-DSA-128s (FIPS 205) proofs over
  DKG Knowledge Asset seals;
- wallet-signed PQC key bindings, revocation and rotation;
- independent DKG V10 Merkle-root and EIP-712 author verification;
- plain JSON-RPC on-chain verification (`getMerkleRoots`, `ownerOf`,
  `KnowledgeAssetCreated`);
- printable evidence reports, portable signed packs and RFC 3161 timestamps;
- a fail-closed hybrid TLS 1.3 proxy with `X25519MLKEM768`, SPKI pinning,
  ML-DSA certificate policy, mTLS/CRL hot reload, SSE and rate limits;
- a two-node local DKG sync/verification reference.

It is **not** a replacement for DKG's on-chain identity. The DKG EIP-712 author
attestation, NFT ownership and wallet binding remain secp256k1. The PQC proof
protects content/evidence integrity; it does not make the whole DKG protocol
quantum-safe.

## Repositories and releases

| Project | Repository | Release | Commit |
|---|---|---|---|
| Master architecture + doctor | `a-51-50/pqc-suite-master-architecture` | `v0.1.6` | `24b0e53` |
| DKG PQC signer | `a-51-50/pqc-dkg-signer` | `v0.1.6` | `9388343` |
| TLS 1.3 proxy connector | `a-51-50/pqc-tls-proxy-connector` | `v0.1.4` | `c2f4328` |

All three are independent Cargo packages (`publish = false`), with no shared
workspace and no path dependency. The full git history is preserved.

## Verification gate

From the master repository:

```powershell
# NASM is required on Windows for aws-lc-rs.
$env:PATH = 'C:\Program Files\NASM;' + $env:PATH
# cargo-audit is optional but required for the audit step.
cargo install cargo-audit --locked
.\scripts\verify.ps1 -Slow -Soak -Audit
```

Expected result:

- signer: **90 default / 93 with `slh-dsa-128s`** tests;
- proxy: **32 active + 1 opt-in soak**;
- master doctor: **76/76**;
- `cargo audit`: **0 vulnerabilities**; only documented unmaintained-crate
  warnings (`rustls-pemfile`, `paste`, dev-only `pqcrypto-*`);
- clippy and fmt clean.

The proxy soak is also available directly:

```powershell
cargo test --locked soak_proxy_requests -- --ignored --nocapture
```

## Live Base Sepolia evidence

All transactions were checked against `https://sepolia.base.org`; the storage
contract is `0x2b2e1bcb7c52a1587264e01f6b53782d791e6fa0` and the lifecycle
EIP-712 contract is `0x835F921A0fC8D6365C34A0bB9b37D10C98C1B8c3`.

| Item | Value |
|---|---|
| Node1 KA 1 UAL | `did:dkg:base:84532/0xc2f9478f1f7d6ee2fa2ba21430b0b5b1500c6453/0` |
| Node1 KA 1 tx / block | `0x06ed748541e0375ea0be38a3196f6652371fc63810f8e26eec05699693700613` / `67804934` |
| Node1 KA 2 UAL | `did:dkg:base:84532/0xc2f9478f1f7d6ee2fa2ba21430b0b5b1500c6453/1` |
| Node1 KA 2 tx / block | `0x5250117cf4dff568b8003a3e4680eedbfd619e6bb4ef7ae93f689a96836d9089` / `67819610` |
| Node2 KA UAL | `did:dkg:base:84532/0x54921fbeeaae7256aca1abcd6777ec5afdc37ee4/0` |
| Node2 KA tx / block | `0xdb75afebb2838371bd1f82499f640b52db5141ea98e60998403b431eae767b93` / `67865027` |
| Merkle root (both node1 KAs) | `0x0a4a2551e4a1efc1ae09e08df916a94d877d831939769f3c4c0f7178c1926a1e` |
| Node2 root | `0x4507f394519b73c047d3690872fff3a6f7756c947c1324a60da03453d044afa4` |
| Node1 EIP-712 digest | `0xf064d0d4205c56c63d785ba865374f72e1c0de92aec0dee63d058d7f0d04f094` |
| Node2 EIP-712 digest | `0xa282bb21e89db75d684f8437ca104ffd256bff9f97fd6f08f9370fa2972524fc` |

Both authors produced ML-DSA-65 bundles, printable reports, signed evidence
packs and FreeTSA RFC 3161 timestamps with CMS/TSA verification. Node2 synced
node1's assets and node1 synced node2's asset; both directions were verified.

Public evidence artifacts (`pqc-live-artifacts`) are stored outside the
repositories and can be shared as a separate archive on request. They include
seals, proofs, trust stores, bundles, packs, `.tsr` timestamps, FreeTSA CA and
the node2 VM quads. Private keys and proxy tokens were deleted after the test.

## DKG integration findings

These findings are useful to the DKG team independently of whether this suite is
adopted:

- `getMerkleRoots` returns `(publisher, merkleRoot, timestamp)[]`; it is not a
  raw `bytes32[]`.
- `KnowledgeAssetCreated` stores the root in the second ABI head slot, before
  the variable-length operation string.
- Public Base RPCs cap `eth_getLogs` at a 200-block range; clients must chunk.
- `_meta` subjects preserve EIP-55 checksummed author casing, while UAL/SWM graph
  names use lowercase.
- EIP-712 uses the packed `reservedKaId` (author in the high 160 bits, number in
  the low 96 bits), not the UAL suffix.
- DKG does not replicate the publisher `_meta` seal or KA lifecycle metadata to a
  synced replica. The verifier therefore accepts explicit author R/VS and falls
  back to the seal-derived `_verifiable_memory/{author}/{number}` graph.
- The seal's `kav10Address` is the lifecycle EIP-712 contract, not the storage
  contract used for root/owner reads.

## Security posture

Resolved from the independent review:

- `_meta` casing fallback for the default publisher path;
- key-binding `chainId` enforced against the seal;
- on-chain event author separated from NFT owner;
- latest signed revocation selected by `revokedAt`;
- audit gate in `verify.ps1` and CI;
- proxy authentication before the shared rate limit, with a separate failure
  bucket;
- path traversal and encoded separators rejected;
- mTLS graceful drain and `UPSTREAM_RESPONSE_TOO_LARGE`;
- outer certificate signature algorithm checked under `--require-pqc-cert`;
- upstream URL credentials rejected; SSE warning header added;
- IRI validation before SPARQL interpolation and checked ABI offsets.

Remaining limitations:

- On-chain DKG identity, wallet binding and P2P transport remain classical.
- `rustls-pemfile` and dev-only `pqcrypto-*` crates are unmaintained; there is no
  fixed replacement for `pqcrypto-mldsa` and its AVX2/NEON features are disabled.
- Tags are annotated but not GPG-signed.
- No HSM/PKCS#11 integration and no FIPS 140-3 validation.
- Wide-area multi-host DKG is not tested; the two-node evidence is on one host.
- Signed PDF/PAdES is out of scope; RFC 3161 + HTML + signed pack is the evidence
  format.
- `verify` with a trust store uses current validity while
  `bundle-verify-online` preserves proof-created historical validity. Choose the
  policy explicitly for audits.

## What the receiving team must do

1. Verify the commit SHAs and tags out of band; decide whether signed tags are
   required.
2. Run `.\scripts\verify.ps1 -Slow -Soak -Audit` on a clean machine.
3. Decide whether to transfer the three repositories into the team organization,
   add maintainers, or keep a read-only mirror. Preserve the three-package split.
4. Do **not** copy the DKG home directories (`pqc-testnet-home*`) into the
   handoff: they contain wallets, keystore material, auth tokens and logs.
5. Plan the protocol-level PQC work: on-chain identity/wallet signatures, P2P
   transport and DKG `_meta` replication.
6. Add HSM/PKCS#11 with a PQC-capable token and start a FIPS 140-3 validation
   process if required.
7. Decide the evidence retention policy and whether PAdES is needed.

## Status

Review blockers and low-sweep hardening are closed in the tagged releases. The
suite is ready for a technical review/handoff under the scope above; it is not a
claim of a fully quantum-resistant DKG or a production-certified module.

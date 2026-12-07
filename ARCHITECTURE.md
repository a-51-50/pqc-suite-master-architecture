# Architecture

## 1. Three independent projects

```text
suite-root/
├── 00_master_architecture/           # docs + pqc-suite-doctor
├── pqc-dkg-signer/                   # DKG seal PQC attestations
└── pqc-tls-proxy-connector/          # TLS 1.3 hybrid reverse proxy
```

There is no shared Cargo workspace, no path dependency between the two code
projects, and no merged binary. The master doctor inspects them as external
projects.

## 2. Trust boundaries

```text
[AI agent / DKG MCP client]
        |
        | HTTP on loopback, optional X-PQC-Proxy-Token
        v
[pqc-tls-proxy-connector]
        |
        | TLS 1.3, X25519MLKEM768, certificate validation
        v
[remote DKG V10 node]
        |
        | EIP-712 author attestation (secp256k1)
        v
[DKG chain / Verifiable Memory]

[pqc-dkg-signer] -- detached PQC proof --> [evidence bundle / companion KA]
        ^
        |
  DKG finalize response: merkleRoot, eip712Digest, reservedKaId,
  authorAddress, chainId, kav10Address, schemeVersion
```

The proxy protects the HTTP leg. The signer protects content authenticity. The
DKG node still owns the publish lifecycle and the on-chain author attestation.

## 3. DKG-native seal flow

1. Agent writes quads into a named Working Memory Knowledge Asset.
2. `finalize` computes the canonical n-quads `merkleRoot` and returns the
   `eip712Digest`, `authorAddress`, `reservedKaId`, `schemeVersion`, `chainId`
   and `kav10Address`.
3. `pqc-dkg-signer sign` creates a detached ML-DSA-65 attestation over a
   canonical envelope containing those fields plus profile, key ID, context
   graph, created/expires, nonce and the PQC public key.
4. The detached proof is stored in a **companion proof/evidence KA** or an
   external evidence bundle. It is not inserted into the data graph after
   finalize.
5. The data KA is shared and published normally. The companion proof KA can be
   finalized and published under the same author or a dedicated evidence
   publisher key.

Why not put the proof inside the asset? Because the proof signs the Merkle root;
adding it to the data changes that root and makes the DKG seal stale. DKG's own
EIP-712 seal lives in `_meta`, outside the data root, and this design follows that
pattern.

## 4. Key binding

A PQC signature proves possession of a key, not authorship. The PQC public key
must be bound to the DKG author:

- **v0.1:** an explicit `TrustStore` maps `authorAddress + keyId + profile` to a
  public key, validity window and revocation flag. The verifier requires this
  binding by default.
- **Implemented:** a wallet-signed `PqcKeyBinding` Knowledge Asset, with signed
  revocation and rotation, is published to DKG shared memory and fetched back
  for verification. The binding contains the key ID, public-key hash, profile,
  validity window and revocation reference.
- **Long term:** a DKG protocol extension can carry the PQC signature next to the
  EIP-712 seal in `_meta`, but this requires DKG team coordination.

## 5. TLS policy

Strict mode:

- TLS 1.3 only.
- `X25519MLKEM768` is the only offered key-exchange group.
- `negotiated_key_exchange_group()` is checked after the handshake.
- Resumption and 0-RTT are disabled.
- rustls is pinned at a version that includes the GHSA-w44r-93j7-qv28 fix.
- Upstream must be HTTPS; the proxy never forwards to plaintext.

Legacy mode (`--allow-legacy-tls`) is a bounded migration escape hatch. It adds
X25519/P-256/P-384 and emits `X-PQC-Transport-Warning: LEGACY_ECC_ONLY` when a
classical group is used.

`--allow-plaintext-upstream` is a separate local-development mode for a DKG node
that only exposes loopback HTTP. It is restricted to `127.0.0.1`/`localhost`/`::1`,
cannot be combined with certificate pinning or `--require-pqc-cert`, and marks
responses with `X-PQC-Transport: PLAINTEXT_DEV` plus a warning.

Hybrid KEX protects confidentiality. Certificate authentication is still
validated by the configured roots, but the proxy does not assert that the
upstream certificate is PQC by default. A private ML-DSA CA can close that gap;
the public web PKI cannot yet. The experimental `--require-pqc-cert` flag
requires both the leaf certificate signature and the leaf SubjectPublicKeyInfo
algorithm to be ML-DSA-44/65/87. The integration suite generates an ML-DSA-65
certificate/key and validates the positive handshake; an ECDSA certificate is
rejected. A production deployment still needs its own private ML-DSA CA and
trust distribution.

## 6. Components and failure modes

| Component | Failure | Behavior |
|---|---|---|
| Proxy | Upstream lacks hybrid KEX | `502 PQC_HANDSHAKE_REQUIRED` |
| Proxy | Missing/invalid client token | `401 UNAUTHORIZED` |
| Proxy | Body over limit | `413 PAYLOAD_TOO_LARGE` |
| Proxy | Upstream timeout | `504 UPSTREAM_TIMEOUT` |
| Signer | Wrong author/key binding | report invalid, exit 2 |
| Signer | Expired/revoked key | report invalid |
| Signer | Tampered metadata/signature | report invalid |
| Doctor | Project missing or merged | exit 1 |

Everything fails closed by default. Integrity-only verification requires an
explicit `--allow-unbound` flag and is not suitable for evidence.

## 7. Out of scope

- DKG node-to-node libp2p transport.
- On-chain wallet/NFT post-quantum migration.
- Data-at-rest encryption.
- Upstream WebSocket proxying.
- A replacement for the existing DKG MCP server.
- FIPS 140-3 validation claims.

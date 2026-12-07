# Integration contract

This document is the handoff between the three independent projects. It is
deliberately DKG V10-native.

## 1. Input: DKG finalize response

`pqc-dkg-signer` consumes the non-secret part of the DKG finalize response:

```json
{
  "contextGraphId": "cg:evidence",
  "kaName": "pack-001",
  "merkleRoot": "0x1111...1111",
  "eip712Digest": "0x2222...2222",
  "authorAddress": "0xaaaa...aaaa",
  "reservedKaId": "123456789",
  "schemeVersion": 1,
  "chainId": 8453,
  "kav10Address": "0xbbbb...bbbb"
}
```

`merkleRoot` is the DKG n-quads content commitment. `eip712Digest` is the
EIP-712 digest over the author attestation (author, root, reserved KA id,
scheme version, chain and verifying contract). The PQC proof signs the latter,
so it binds both content and author context.

## 2. Output: detached PQC attestation

```json
{
  "type": "DkgPqcSealAttestation",
  "version": 1,
  "domain": "dkg-pqc-seal/v1",
  "profile": "ml-dsa-65",
  "keyId": "sha256:...",
  "authorAddress": "0xaaaa...aaaa",
  "chainId": 8453,
  "kav10Address": "0xbbbb...bbbb",
  "contextGraphId": "cg:evidence",
  "kaName": "pack-001",
  "reservedKaId": "123456789",
  "schemeVersion": 1,
  "merkleRoot": "0x1111...1111",
  "eip712Digest": "0x2222...2222",
  "created": "2026-12-03T10:00:00Z",
  "expires": "2036-12-03T10:00:00Z",
  "nonce": "001122...eeff",
  "publicKey": "<base64url-no-pad>",
  "signature": "<base64url-no-pad>"
}
```

The signature covers a deterministic, length-prefixed binary envelope containing
every field above except `signature`, including `publicKey`. ML-DSA-65 uses the
FIPS 204 context string `DKG-PQC-SEAL-V1`.

## 3. Placement: companion proof, not data injection

There is no safe way to put this proof inside the data graph after `finalize`:
that changes `merkleRoot` and makes the DKG seal stale. There is also no author
write path to `_meta` for arbitrary proof triples.

Use one of these:

### Option A — companion proof Knowledge Asset (recommended, no DKG fork)

- **KA A (data):** the Evidence/Knowledge Asset. Include the PQC public key, key
  ID and profile as ordinary RDF/data fields, so they are committed by KA A's
  `merkleRoot`.
- **KA B (proof/evidence bundle):** detached PQC attestation, the EIP-712 digest
  and signature reference, the UAL of KA A, trust/key-binding reference,
  timestamp and verification instructions. The signer's `EvidenceBundle` JSON is
  the serializable form of KA B; it includes the expected seal, proof, data
  reference and an optional trust snapshot.
- Finalize and publish both KAs. KA B's on-chain commitment anchors the proof
  bundle; KA A's commitment anchors the content and PQC key.

### Option B — DKG seal extension

Add optional `pqcSignature` / `pqcPublicKey` fields next to the EIP-712 seal in
the DKG `_meta` seal or author attestation. This is cleaner but requires DKG node
and protocol changes. Do not assume it exists today.

### Never

- Do not add `pqcProof` to the data graph after finalize.
- Do not write arbitrary proof triples into `_meta` without a DKG extension.
- Do not hash a JSON-LD document and call it the DKG Merkle root. DKG uses
  n-quads `(subject, predicate, object)` with the graph component excluded.

## 4. End-to-end sequence

```text
Author wallet
  -> key-binding-create -> eth_signTypedData_v4 -> key-binding-sign
  -> key-binding-publish (wallet-signed binding KA, SWM at minimum)

Agent / MCP
  -> POST /api/knowledge-assets
  -> POST /api/knowledge-assets/{name}/wm/write
  -> POST /api/knowledge-assets/{name}/wm/finalize
       <- merkleRoot, eip712Digest, authorAddress, reservedKaId,
          schemeVersion, chainId, kav10Address
  -> pqc-dkg-signer sign (detached proof)
  -> pqc-dkg-signer dkg-verify (recompute root + author attestation)
  -> store proof in KA B / evidence bundle (embed the wallet binding)
  -> pqc-dkg-signer bundle-verify-online (fetch binding from DKG)
  -> pqc-dkg-signer bundle-publish (companion KA lifecycle through the proxy)
       POST /api/knowledge-assets (create, finalize:false)
       POST /api/knowledge-assets/{name}/wm/write
       POST /api/knowledge-assets/{name}/wm/finalize
       POST /api/knowledge-assets/{name}/swm/share
       POST /api/knowledge-assets/{name}/vm/publish (or publish-async + job poll)
```

`bundle-publish` verifies the bundle before the first network call and uses the
local proxy for hybrid TLS and DKG bearer auth. It has been exercised against a
local DKG V10 node and Base Sepolia through the proxy: create, write, finalize,
share and VM publish passed for two KAs; the companion quads were queryable in
SWM/VM and the on-chain root, owner and `KnowledgeAssetCreated` event checks
passed. A second local node synced and cross-verified the same assets.

The proxy forwards these calls and the DKG bearer token. It does not reorder the
lifecycle and does not sign assets.

## 5. Verification algorithm

1. Fetch KA A data and recompute its DKG `merkleRoot`; compare to the expected
   on-chain/KA A commitment.
2. Verify the DKG EIP-712 author attestation and recover `authorAddress`.
3. Fetch KA B/proof bundle. Check that it references KA A's UAL and expected
   `merkleRoot`/`eip712Digest`.
4. Check the PQC attestation's profile is allowlisted.
5. Check `keyId == H(profile || 0x00 || publicKey)`.
6. Resolve the authoritative key binding: fetch the wallet-signed
   `DkgPqcKeyBinding` (or key-revocation) from the DKG shared-memory graph, or
   from a trust cache pinned to the same binding hash. Check author + key ID +
   profile + public key; check the validity window against `proof.created` and
   the revocation effective time.
7. Verify the ML-DSA-65 (or SLH-DSA-128s) signature over the canonical envelope.
8. Check created/expires and clock skew; reject future/expired proofs.
9. Require all checks to pass. Integrity-only mode requires an explicit
   `--allow-unbound` flag and must not be used for evidence.

`pqc-dkg-signer dkg-verify` implements steps 1, 2, 6, 7 and 8 for public KAs:
it recomputes the V10 structured Merkle root, rebuilds the
`KnowledgeAssetsLifecycle/3.0.0` `AuthorAttestation` digest, and recovers the
author from the compact `(r, vs)` seal signature. `dkg-verify-online` resolves
the KA's `assertionGraph`, fetches SWM quads and reads the seal signature from
`_meta`.

`dkg-verify-onchain` adds the EVM JSON-RPC cross-check: `eth_chainId`, the latest
`DKGKnowledgeAssets.getMerkleRoots(kaId)` entry and `ownerOf(kaId)`.

Still open on the independent-verifier track:

- full XSD value-space canonicalization for arbitrary non-store-canonical terms;
- private-subtree reconstruction (private roots must currently be supplied);
- a synced DKG replica does not receive the publisher `_meta` seal or KA
  lifecycle metadata; the verifier therefore accepts explicit author R/VS and
  falls back to the seal-derived VM graph.

## 6. Key binding contract

### 6.1 Authoritative artifact — `DkgPqcKeyBinding`

The DKG author wallet signs an EIP-712 payload. The full signed JSON is embedded
in one RDF literal so verification reconstructs the exact signed bytes.

```json
{
  "type": "DkgPqcKeyBinding",
  "version": 1,
  "authorAddress": "0xaaaa...aaaa",
  "keyId": "sha256:...",
  "profile": "ml-dsa-65",
  "publicKey": "<base64url-no-pad>",
  "validFrom": "2026-01-01T00:00:00Z",
  "validUntil": "2030-01-01T00:00:00Z",
  "revocationUri": "urn:dkg:pqc:keyrevocation:...",
  "chainId": 8453,
  "created": "2026-01-01T00:00:00Z",
  "eip712Digest": "0x...",
  "signature": "0x<65-byte r||s||v>"
}
```

EIP-712 domain (separate from the DKG KA attestation domain):

```text
name="DKG PQC Key Registry"
version="1"
chainId=<DKG chain>
verifyingContract=0x0000000000000000000000000000000000000000

PqcKeyBinding(address author,string keyId,string profile,bytes publicKey,
              string validFrom,string validUntil,string revocationUri,
              string created)
```

DKG placement:

```text
subject:   urn:dkg:pqc:keybinding:<keyId-hex>
predicate: http://dkg.io/ontology/pqcKeyBinding
object:    "<full signed binding JSON>"
```

Index predicates: `pqcKeyBindingHash`, `pqcAuthor`, `pqcKeyId`, `pqcProfile`,
`pqcEip712Digest`, `pqcValidFrom`, `pqcValidUntil`, `pqcRevocationUri`.

### 6.2 Revocation — `DkgPqcKeyRevocation`

```json
{
  "type": "DkgPqcKeyRevocation",
  "version": 1,
  "authorAddress": "0xaaaa...aaaa",
  "keyId": "sha256:...",
  "revokedAt": "2028-01-01T00:00:00Z",
  "reason": "rotation",
  "chainId": 8453,
  "eip712Digest": "0x...",
  "signature": "0x<65-byte r||s||v>"
}
```

EIP-712 type:
`PqcKeyRevocation(address author,string keyId,string revokedAt,string reason)`.
Placement is `urn:dkg:pqc:keyrevocation:<keyId-hex>` with predicate
`http://dkg.io/ontology/pqcKeyRevocation`.

Revocation is effective from `revokedAt`: proofs created before that instant
remain historically valid, while current-state verification treats the key as
revoked.

### 6.3 Local cache — `TrustStore`

The trust store caches verified bindings and pins their hashes; it is not the
root of trust.

```json
{
  "version": 1,
  "keys": [
    {
      "authorAddress": "0xaaaa...aaaa",
      "keyId": "sha256:...",
      "profile": "ml-dsa-65",
      "publicKey": "<base64url-no-pad>",
      "validFrom": "2026-01-01T00:00:00Z",
      "validUntil": "2030-01-01T00:00:00Z",
      "revoked": false,
      "label": "Umanitek evidence signer",
      "bindingSha256": "sha256:<signed binding JSON hash>",
      "bindingEip712Digest": "0x...",
      "revokedAt": "2028-01-01T00:00:00Z",
      "revocationSha256": "sha256:<signed revocation JSON hash>"
    }
  ]
}
```

## 7. Error contract

| Condition | Result |
|---|---|
| PQC signature missing/invalid | fail closed |
| Profile unknown/not allowlisted | fail closed |
| `merkleRoot` or `eip712Digest` mismatch | fail closed |
| Author/key binding missing | fail closed by default |
| Key revoked or outside validity | fail closed |
| Proof expired | fail closed |
| Upstream lacks hybrid TLS | `502 PQC_HANDSHAKE_REQUIRED` |
| Client token missing | `401 UNAUTHORIZED` |
| Body over limit | `413 PAYLOAD_TOO_LARGE` |

## 8. Compatibility notes

- `schemeVersion` and EIP-712 domain values must be taken from the live finalize
  response, not hardcoded.
- DKG `reservedKaId` binding is required; do not sign only the old
  `(contextGraphId, merkleRoot, author, schemeVersion)` tuple.
- DKG may stop binding `contextGraphId` in EIP-712; the PQC envelope still binds
  it explicitly for replay scope.
- The DKG Merkle root uses **keccak256**, not SHA-256. Treat hash collision
  security as ~128-bit classical and do not claim 192-bit content integrity
  merely because ML-DSA-65 is category 3.

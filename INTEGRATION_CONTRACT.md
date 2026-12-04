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
Agent / MCP
  -> POST /api/knowledge-assets
  -> POST /api/knowledge-assets/{name}/wm/write
  -> POST /api/knowledge-assets/{name}/wm/finalize
       <- merkleRoot, eip712Digest, authorAddress, reservedKaId,
          schemeVersion, chainId, kav10Address
  -> pqc-dkg-signer sign (detached proof)
  -> store proof in KA B / evidence bundle
  -> pqc-dkg-signer bundle-publish (companion KA lifecycle through the proxy)
       POST /api/knowledge-assets (create, finalize:false)
       POST /api/knowledge-assets/{name}/wm/write
       POST /api/knowledge-assets/{name}/wm/finalize
       POST /api/knowledge-assets/{name}/swm/share
       POST /api/knowledge-assets/{name}/vm/publish (or publish-async + job poll)
```

`bundle-publish` verifies the bundle before the first network call and uses the
local proxy for hybrid TLS and DKG bearer auth. It has been exercised against a
local DKG V10 node through the proxy: create, write, finalize and share passed,
and the six companion quads were queryable in SWM. That node's mock-chain
publisher signer blocked the final VM mint, so the live run used `--stage-only`.
A funded EVM testnet node is still required for the VM/on-chain step.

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
6. Resolve the key binding: author + key ID + profile + public key; check
   revocation and validity window.
7. Verify the ML-DSA-65 (or SLH-DSA-128s) signature over the canonical envelope.
8. Check created/expires and clock skew; reject future/expired proofs.
9. Require all checks to pass. Integrity-only mode requires an explicit
   `--allow-unbound` flag and must not be used for evidence.

## 6. Key binding contract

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
      "label": "Umanitek evidence signer"
    }
  ]
}
```

The binding must eventually be published by the author wallet as a DKG KA or
transparency-log entry. A local trust store is a v0.1 bootstrap, not a complete
identity system.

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
- The DKG Merkle root uses SHA-256, so content-collision security is 128-bit even
  when ML-DSA-65 is category 3. Document this rather than claiming 192-bit
  content integrity.

# ADR 0007 — Wallet-signed key binding artifact

Status: accepted
Date: 2026-12-04
Supersedes the "next step" clause of ADR 0003; the trust-store rules remain.

## Context

ADR 0003 made the PQC key binding mandatory but left the root of trust in a
local trust-store file. That proves only that the operator configured a key, not
that the DKG author approved it. A verifier that receives a proof plus a local
file still trusts the sender's configuration.

## Decision

- The authoritative artifact is a `DkgPqcKeyBinding`: the full signed JSON is
  embedded in one RDF literal in a companion Knowledge Asset.
- The DKG author wallet signs an EIP-712 payload with a domain separate from the
  DKG Knowledge Asset attestation domain:
  - `name = "DKG PQC Key Registry"`, `version = "1"`,
    `verifyingContract = 0x000...000`, `chainId = DKG chain`.
  - type `PqcKeyBinding(address author,string keyId,string profile,bytes
    publicKey,string validFrom,string validUntil,string revocationUri,string
    created)`.
- Domain separation is mandatory: a binding signature must never be replayable
  as a DKG author attestation or vice versa.
- `keyId` is still `sha256(profile || 0x00 || publicKey)` and is covered twice:
  explicitly as a string and implicitly through the public key.
- Revocation is a second wallet-signed artifact, `DkgPqcKeyRevocation`, with
  `revokedAt` and `reason`. It is effective from `revokedAt`: proofs created
  earlier remain historically valid; current-state verification treats the key
  as revoked.
- Binding and revocation are published under stable subjects
  `urn:dkg:pqc:keybinding:<keyId-hex>` and
  `urn:dkg:pqc:keyrevocation:<keyId-hex>` in the context graph's shared-memory
  layer.
- The local `TrustStore` becomes a cache. Entries imported from a binding pin
  `bindingSha256` and `bindingEip712Digest`; revocation pins
  `revocationSha256` and `revokedAt`.
- `EvidenceBundle` embeds the binding when present and fails if the trust
  snapshot names a binding that is not embedded or does not match.
- `bundle-verify-online` fetches the binding and revocation from DKG by `keyId`,
  verifies the wallet signatures, and requires the embedded binding hash to
  equal the DKG-stored one.

## Consequences

- A verifier can establish authorship from DKG data plus the proof, without a
  locally pre-shared trust file.
- The signer still does not touch wallet private keys: it emits EIP-712 typed
  data and verifies a 65-byte signature produced by the operator's wallet.
- The binding JSON is duplicated in the evidence bundle and its own KA. This is
  intentional: the bundle stays self-contained, and the KA is discoverable.
- DKG lookup does not yet verify the DKG Merkle root or the on-chain EIP-712
  attestation. That independent verifier remains a separate P0 task.
- Key rotation is a new binding plus a signed revocation. `key-binding-rotate-plan`
  emits both unsigned artifacts and their wallet typed data; after the author
  signs them, `key-binding-rotate-apply` verifies both and updates the trust
  cache atomically.

## Validation

- The manually encoded EIP-712 digest is locked by a test vector generated with
  ethers v6 `TypedDataEncoder.hash`.
- Tests cover wallet-signature recovery, wrong-author rejection, high-S
  rejection, tamper rejection, signed revocation, DKG binding/revocation fetch
  (mock transport), embedded-binding verification and snapshot mismatch.
- Live local DKG V10 SWM validation: an 8-quad binding KA and a 6-quad
  revocation KA were published and fetched back by key ID; `bundle-verify-online`
  passed with the DKG-fetched binding, and a revocation dated after the proof
  preserved historical validity.

# ADR 0002 — DKG-native PQC seal, detached from the data root

Status: accepted
Date: 2026-12-03

## Context

DKG V10 Knowledge Assets are RDF quads with a canonical n-quads `merkleRoot`
and an EIP-712 author attestation (`eip712Digest`). A JSON-LD wrapper with an
embedded `pqcProof` does not map to that model. A proof inside the data graph
also changes the Merkle root, and a proof added after finalize makes the seal
stale. `_meta` is system-generated and not an author-writable proof store.

## Decision

- The signer consumes the DKG finalize response and signs a canonical envelope
  containing `merkleRoot`, `eip712Digest`, author, chain, contract, context
  graph, `reservedKaId`, `schemeVersion`, profile, key ID, created/expires,
  nonce and the PQC public key.
- The existing EIP-712 secp256k1 attestation remains the classical half; the
  PQC signature is an additional detached attestation.
- The proof is stored in a companion proof/evidence Knowledge Asset or an
  external evidence bundle, not in the data graph.
- The PQC public key and key ID are committed in the data KA or a key-binding
  record; the detached signature is outside the root it signs.
- A future DKG seal extension may move the proof into `_meta`, but only with DKG
  protocol support.

## Consequences

- No hard fork and no JSON-LD canonicalization guesswork.
- The proof is independently verifiable and cannot invalidate the DKG seal.
- The companion KA adds one publication and a reference to maintain.
- The original master phrase "PQC signature inside the content" is superseded.

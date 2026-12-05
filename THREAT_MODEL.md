# Threat model

## 1. Assets

- Integrity and authenticity of DKG Knowledge Assets and forensic evidence packs.
- DKG author identity and NFT ownership records.
- PQC private keys, DKG bearer tokens and local client tokens.
- Confidentiality of agent-to-DKG HTTP traffic.
- The evidence bundle's chain of custody: data root, PQC proof, timestamps and
  key-binding record.

## 2. Adversaries

| Adversary | Capability |
|---|---|
| Passive recorder | Stores TLS traffic today (HNDL) and decrypts later |
| Active network attacker | MITM, downgrade, handshake manipulation |
| Malicious publisher | Creates valid signatures under its own unbound key |
| Compromised key holder | Signs until revocation is observed |
| Insider/operator | Misconfigures legacy mode or trust store |
| Quantum adversary | Breaks ECC/RSA signatures and key exchange |
| Supply-chain attacker | Compromised crate, build, or update channel |

## 3. Threats and mitigations

### T1. ECC signature break

A future quantum adversary forges Ed25519/secp256k1 signatures on assets or
attestations.

Mitigation: a detached ML-DSA-65 signature over the DKG `eip712Digest` and
context; the existing EIP-712 secp256k1 attestation remains the classical half.
Verification is logical AND: both must pass.

Residual: on-chain NFT ownership and wallet transactions remain secp256k1.
PQC content proofs do not migrate the chain itself.

### T2. Harvest Now, Decrypt Later (HNDL)

Traffic captured today is decrypted after a quantum computer exists.

Mitigation: TLS 1.3 with `X25519MLKEM768` only in strict mode. No classical
fallback, no resumption, no 0-RTT. Certificate authentication remains classical
unless a private ML-DSA CA is deployed.

Residual: TLS termination by a CDN can leave a classical origin leg.

### T3. Downgrade and parser attacks

An attacker removes the PQC signature, relabels the profile, or changes proof
metadata so a verifier checks only the classical path.

Mitigation: the canonical proof envelope signs the profile, key ID, author,
chain, contract, context graph, `reservedKaId`, `schemeVersion`, `merkleRoot`,
`eip712Digest`, created/expires, nonce and the public key. The verifier enforces
an allowlisted profile and the expected DKG seal. Missing or malformed PQC
material fails closed.

### T4. Self-signed identity

A valid PQC signature only proves that the signer possessed a key. It does not
prove that the key belongs to the claimed DKG author.

Mitigation: **key binding** is mandatory by default. The `TrustStore` maps the
author address and key ID to a public key with a validity window and revocation
flag. Later, publish the binding as a DKG KA or transparency-log entry signed by
the author wallet.

Residual: a compromised trust store or a binding forged with a stolen wallet key
is out of scope for this layer.

### T5. Proof placement and circularity

If the proof is placed inside the data graph after finalize, the Merkle root
changes and the DKG seal becomes stale. If the proof is inside the data before
finalize, the signature covers a root that includes the signature.

Mitigation: detached proof in a companion evidence KA/bundle. The PQC public key
and key ID are committed in the data or binding record; the signature is outside
the root it signs.

### T6. Replay and cross-chain confusion

An old proof is replayed on another chain, contract, context graph or KA slot.

Mitigation: the signed envelope includes chain ID, contract address, context
graph, `reservedKaId`, `schemeVersion`, created/expires and a random nonce.
Verification compares all of them to the expected finalize response.

### T7. Key compromise and revocation

A PQC key is stolen or an old key remains trusted.

Mitigation: key IDs, validity windows, `revoked` flags and rotation in the trust
store. The verifier checks the binding's validity at verification time.

### T8. TLS fallback

A server or connection reuse causes a classical X25519 handshake even though the
client prefers hybrid.

Mitigation: strict mode offers only `X25519MLKEM768`, configures TLS 1.3 only,
disables resumption/0-RTT, checks the negotiated group, and pins a rustls
version containing the GHSA-w44r-93j7-qv28 fix.

### T9. Classical server authentication

Hybrid KEX does not make the certificate signature post-quantum.

Mitigation: document it, validate the chain, and offer an optional private
ML-DSA CA. The proxy sends `X-PQC-Auth:
CERT_CHAIN_VALIDATED_PQC_AUTH_NOT_ASSERTED` so callers cannot mistake KEX for
full PQC authentication.

### T10. DKG node-to-node and on-chain layers

The proxy covers HTTP only. DKG libp2p transport and the chain's secp256k1
transactions are outside its scope.

Mitigation: explicit scope statement; do not claim end-to-end PQC for layers the
proxy does not cover.

### T11. Implementation and supply-chain defects

Pure-Rust PQC crates are not independently audited; TLS/HTTP stacks can have
parsing bugs.

Mitigation: pinned versions, `#![forbid(unsafe_code)]` in the local crates,
tamper/downgrade/key-substitution tests, the TLS fallback regression suite, and
a plan for ACVP/cross-implementation vectors and fuzzing. FIPS 204/205 algorithm
compliance is not FIPS 140-3 module validation.

### T12. Cross-node verification metadata

A synced DKG replica stores the anchored VM quads but not the publisher's
`_meta` seal or KA lifecycle metadata. Verifying with externally supplied author
R/VS trusts that source, and a replica's KA metadata may be absent or stale.

Mitigation: the verifier recomputes the V10 root and EIP-712 digest from the
signed seal fields, recovers the author from the compact signature, and fails
closed on mismatch. The fallback VM graph name is derived from the signed seal,
not from mutable metadata. Operators should obtain R/VS from the publisher or
another authoritative source and cross-check the on-chain root/owner where
possible.

## 4. Residual risk register

| Risk | Status | Owner |
|---|---|---|
| On-chain wallet/NFT remains ECC | Accepted for v0.1 | DKG protocol / chain |
| Public web PKI has no ML-DSA certs | Accepted, documented | PKI ecosystem |
| CDN terminates TLS before origin | Deployment-specific | Operator |
| Trust store is a local file | Accepted for v0.1 | Operator |
| PQC crates not independently audited | Accepted with pins + tests | Maintainers |
| Full streaming/SSE proxying absent | Accepted for v0.1 | Proxy maintainers |
| DKG P2P transport not covered | Out of scope | DKG protocol |
| Replica `_meta`/KA metadata not replicated | Accepted; R/VS external + root recompute | Operator |

## 5. Security invariants

1. A verification result is `true` only if the PQC signature, expected DKG seal,
   profile allowlist, expiry policy and key binding all pass.
2. A strict-mode upstream connection is accepted only if the negotiated group is
   `X25519MLKEM768`.
3. Secrets are never logged; key files are encrypted with Argon2id + AES-256-GCM.
4. The proxy never exposes the DKG bearer token to the agent.
5. The signer never holds a DKG wallet private key.

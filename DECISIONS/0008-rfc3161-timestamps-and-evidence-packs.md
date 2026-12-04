# ADR 0008 — RFC 3161 timestamps and verifiable evidence packs

Status: accepted
Date: 2026-12-04

## Context

The PQC seal proves that the author signed a DKG finalize response. It does not
prove when the bundle existed to a third party, and a directory of JSON files is
easy to alter in transit. Reviewers also need a repeatable way to check a
received pack without reconstructing every command by hand.

A full CMS/PKI implementation would add a large parser and certificate-path
surface to the signer. OpenSSL already implements RFC 3161 token verification
and TSA chain validation.

## Decision

- Timestamps are detached and cover the **exact `bundle.json` bytes**, not the
  canonical bundle hash. The `.tsr` reply and a metadata JSON are stored next to
  the bundle.
- The client builds a DER `TimeStampReq` with SHA-256, a 64-bit random nonce and
  `certReq = TRUE`. It requires a granted status, a token, a matching message
  imprint and a matching nonce.
- TSA traffic uses a public HTTPS client with webpki roots. It never attaches
  the proxy mTLS identity. Redirects are not followed, URL credentials are
  rejected, replies are streamed up to 4 MiB, and plaintext is allowed only on
  loopback for tests.
- CMS token signature and TSA chain verification are delegated to
  `openssl ts -verify` when `--tsa-ca` is supplied. Without it, the signer does
  not claim those checks.
- `bundle-pack` preserves the raw input `bundle.json` bytes and writes the
  derived artifacts, printable report, optional trust snapshot, optional
  timestamp and a SHA-256 manifest. When `--tsr` is supplied, the timestamp is
  validated against the exact bundle bytes before any pack file is written.
- The manifest is an integrity aid. With `--key`, the signer also writes
  `manifest.sig.json`, a detached PQC signature over the exact manifest bytes
  under a dedicated pack-manifest context. It records the key ID, profile,
  public key, manifest hash and signature; the signing key must match the
  bundle proof key.
- `bundle-pack-verify` checks manifest shape, path safety (no absolute paths,
  separators, `..`, symlinks or duplicates), file sizes and SHA-256 values, the
  canonical bundle hash, the bundle proof/trust policy, the timestamp binding
  and any detached manifest signature. File hashes are streamed.
- Passphrase rotation (`key-rekey`) re-encrypts the same key under a new
  passphrase. It refuses the same normalized source/destination, an unchanged
  or empty passphrase, and a wrong old passphrase; it reloads the new file and
  verifies that the key ID is preserved.

## Consequences

- A pack recipient can verify offline integrity without a TSA or network; full
  TSA trust additionally needs OpenSSL and a trusted TSA CA bundle.
- TSA availability and clock quality are operational dependencies. A TSA
  outage does not invalidate existing proofs, only the ability to add a new
  timestamp.
- The pack manifest cannot prove authorship by itself. Without `--key` it is an
  integrity aid; with `--key` it binds the pack to the bundle proof key. The
  bundle proof, wallet binding and timestamp token remain authoritative.
- Passphrase rotation does not rotate the key. A compromised key still requires
  the wallet-signed revocation and binding-rotation flow from ADR 0007.
- HSM/OS keystore integration and FIPS validation remain outside this decision.

## Validation

- Unit tests build and parse `TimeStampReq`/`TimeStampResp`, including granted
  and rejected statuses, wrong imprint/nonce, trailing DER and indefinite
  lengths.
- A loopback mock TSA covers the HTTP path, metadata, redirect rejection and
  content-type checks.
- `tests/openssl_tsa.rs` generates a throwaway CA and TSA certificate, feeds the
  signer's DER request to `openssl ts -reply`, parses the real CMS token, and
  confirms `openssl ts -verify` accepts it. The test is skipped when OpenSSL is
  absent.
- A cargo-fuzz target exercises the DER/CMS/TSTInfo parser.
- Pack tests cover manifest hashes, raw bundle bytes, timestamp binding, tampered
  files, unsafe paths, duplicate names and detached manifest signatures.

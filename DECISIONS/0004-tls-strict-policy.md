# ADR 0004 — Strict hybrid TLS policy

Status: accepted
Date: 2026-12-03

## Context

`X25519MLKEM768` is standardized in RFC 10024 and supported by rustls with the
aws-lc-rs provider. Merely preferring the group is insufficient: a server can
select X25519, and rustls had a fallback issue tracked as
GHSA-w44r-93j7-qv28.

## Decision

- Strict mode offers **only** `X25519MLKEM768`.
- TLS 1.3 is the only enabled protocol.
- Session resumption and 0-RTT are disabled.
- The negotiated key-exchange group is checked after the handshake.
- rustls is pinned at a version containing the fallback fix (0.23.46+; this
  project uses 0.23.48).
- Upstream must be HTTPS.
- `--allow-legacy-tls` is an explicit, loud migration mode; it emits
  `X-PQC-Transport-Warning: LEGACY_ECC_ONLY`.
- Hybrid KEX is not presented as full PQC authentication. The proxy emits
  `X-PQC-Auth: CERT_CHAIN_VALIDATED_PQC_AUTH_NOT_ASSERTED`.

## Consequences

- A classical-only upstream fails with `502 PQC_HANDSHAKE_REQUIRED`.
- Some legacy DKG deployments will be unreachable until they support the hybrid
  group or the operator enables the bounded legacy window.
- Full PQC server authentication requires a private ML-DSA CA and a future
  certificate-policy check.

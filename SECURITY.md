# Security policy

This repository contains the architecture, threat model, integration contract,
ADRs, test matrix and the `pqc-suite-doctor` conformance checker. Runtime
cryptography lives in the two independent projects:

- `pqc-dkg-signer`
- `pqc-tls-proxy-connector`

## Reporting a vulnerability

Use the repository's **Security → Report a vulnerability** flow (GitHub private
security advisory). Do not open a public issue for an exploitable bug.

Reports about the doctor should include the failing check id and the exact
`cargo run -- --root .. --run-tests` output with paths redacted if needed.

## Security properties of the doctor

- It fails non-zero if a project is missing, merged, or lacks a required
  security marker.
- It checks package separation, `publish = false`, required crypto markers,
  test suites and documentation presence.
- It does not execute production traffic, hold keys or sign assets.

## Known limitations

- The doctor is a conformance smoke test, not a formal audit.
- The architecture assumes the DKG node, proxy and signer are operated by
  trusted parties; see `THREAT_MODEL.md`.
- On-chain verification has been run against Base Sepolia for live KAs: root,
  NFT owner and `KnowledgeAssetCreated` event checks pass. The event scan is
  bounded to 200-block `eth_getLogs` chunks.
- No FIPS 140-3 validation is claimed for the suite.

## Response

Best effort for a research project: acknowledgement within 5 business days,
triage within 10, and a fix or mitigation plan when the report is reproducible.

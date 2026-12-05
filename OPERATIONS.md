# Operations runbook

This is the operator checklist for the PQC suite. It assumes the signer and
proxy are separate deployments and that the DKG node remains the source of
truth. Never put a PQC signature inside the data root after `finalize`.

## 1. Prerequisites

- Rust stable 1.87 or newer.
- A DKG V10 node with an API token.
- The proxy deployed with `DKG_BEARER_TOKEN` and, optionally,
  `DKG_PQC_PROXY_CLIENT_TOKEN`.
- A protected directory for encrypted key files and the trust store.
- The DKG author wallet available in a wallet that can sign EIP-712 typed data.

Set the passphrase only in the environment of the signing process:

```powershell
$env:DKG_PQC_PASSPHRASE = "<from-a-secret-store>"
```

Do not store the passphrase in shell history, a repository, the proxy config or
the DKG node config.

## 2. Key lifecycle

### Generate and back up

```powershell
cargo run -- keygen --out .\keys\author-2026.bin
cargo run -- key-id --key .\keys\author-2026.bin
```

Back up the encrypted key file and the passphrase separately. On Unix the file
is created with mode `0600`; on Windows keep it in a user-protected directory.

### Create and publish the wallet binding

```powershell
cargo run -- key-binding-create --key .\keys\author-2026.bin `
  --author 0x<dkg-author> --chain-id 8453 `
  --valid-from 2026-01-01T00:00:00Z --valid-until 2030-01-01T00:00:00Z `
  --out .\binding.json --typed-data .\binding-typed-data.json

# Sign binding-typed-data.json with eth_signTypedData_v4 in the author wallet.
cargo run -- key-binding-sign --binding .\binding.json `
  --signature 0x<wallet-signature> --out .\binding-signed.json
cargo run -- key-binding-verify --binding .\binding-signed.json
cargo run -- key-binding-trust --binding .\binding-signed.json --trust .\trust.json

cargo run -- key-binding-publish --binding .\binding-signed.json `
  --context-graph "<cg>" --stage-only --proxy http://127.0.0.1:8900
```

If the signing wallet is not a local DKG agent, add
`--ka-author 0x<local-agent>` to the publish command. The wallet signature
inside the artifact remains authoritative.

## 3. Seal, bundle and publish a Knowledge Asset

```powershell
# 1. DKG finalize returns merkleRoot, eip712Digest, reservedKaId, chain, KAV10.
# 2. Sign the finalize response.
cargo run -- sign --seal .\seal.json --key .\keys\author-2026.bin `
  --out .\proof.json

# 3. Package the evidence bundle with the embedded wallet binding.
cargo run -- bundle-create --seal .\seal.json --proof .\proof.json `
  --trust .\trust.json --key-binding .\binding-signed.json `
  --ual "<ual>" --out .\bundle.json

# 4. Produce a printable report for reviewers.
cargo run -- bundle-report --bundle .\bundle.json --trust .\trust.json `
  --out .\evidence-report.html

# 4a. Anchor the exact bundle bytes with an RFC 3161 timestamp.
cargo run -- bundle-timestamp --bundle .\bundle.json `
  --tsa-url https://<tsa> --out .\bundle.tsr
cargo run -- bundle-timestamp-verify --bundle .\bundle.json `
  --tsr .\bundle.tsr --meta .\bundle.tsr.json
# Add --tsa-ca .\tsa-ca.pem for full OpenSSL CMS/TSA chain verification.

# 4b. Pack artifacts, report and timestamp for archival.
cargo run -- bundle-pack --bundle .\bundle.json --trust .\trust.json `
  --tsr .\bundle.tsr --key .\keys\author-2026.bin --out-dir .\evidence-pack

# 4c. Verify the received pack against its manifest and signature.
cargo run -- bundle-pack-verify --dir .\evidence-pack --trust .\trust.json `
  --require-manifest-signature

# 5. Publish the companion KA. Use --stage-only when SWM staging is the boundary.
cargo run -- bundle-publish --bundle .\bundle.json --trust .\trust.json `
  --context-graph "<cg>" --proxy http://127.0.0.1:8900 --stage-only
```

For DKG async publishing add `--publish-async --poll-interval-secs 2
--wait-timeout-secs 300`. A failed job stops the command; do not retry blindly
without checking the DKG publisher job status.

## 4. Verification

```powershell
# PQC proof + trust cache
cargo run -- verify --proof .\proof.json --seal .\seal.json --trust .\trust.json
cargo run -- bundle-verify --bundle .\bundle.json --trust .\trust.json

# Independent DKG root and author attestation (quads + _meta r/vs)
cargo run -- dkg-verify --seal .\seal.json --quads .\quads.json `
  --author-r 0x<r> --author-vs 0x<vs>

# DKG-fetched binding/revocation, plus DKG root/author re-check
cargo run -- bundle-verify-online --bundle .\bundle.json `
  --context-graph "<cg>" --proxy http://127.0.0.1:8900 `
  --verify-seal --author-r 0x<r> --author-vs 0x<vs>
```

On the publisher node omit `--author-r/--author-vs` to read the `_meta` seal;
on a replica supply them. Without `--verify-seal`, only the binding/revocation
check runs. The on-chain root/owner check remains a separate command.

```powershell
# On-chain root, owner and mint event
cargo run -- dkg-verify-onchain --seal .\seal.json `
  --rpc-url https://<rpc> --storage-contract 0x<DKGKnowledgeAssets> `
  --check-created-event --event-from-block 0x<deployment-block>
```

Use `--event-from-block` to bound the log scan. A certificate/read-authority
failure is not evidence of tampering; investigate the node or RPC first.

## 5. Rotation

```powershell
cargo run -- key-binding-rotate-plan --old-binding .\binding-signed.json `
  --new-key .\keys\author-2026-rotate.bin `
  --valid-from 2026-06-01T00:00:00Z --valid-until 2031-06-01T00:00:00Z `
  --revoked-at 2026-06-01T00:00:00Z --reason "scheduled rotation" `
  --out-dir .\rotation
```

Sign `binding-new-typed-data.json` and `revocation-old-typed-data.json` in the
author wallet, attach both with `key-binding-sign` and
`key-binding-revoke-sign`, then:

```powershell
cargo run -- key-binding-rotate-apply `
  --old-revocation .\rotation\revocation-old-signed.json `
  --new-binding .\rotation\binding-new-signed.json --trust .\trust.json
```

Publish the new binding and the old revocation with
`key-binding-publish` / `key-binding-revoke-publish`. Old proofs remain
historically valid before `revokedAt`.

Passphrase-only rotation keeps the same key and key ID:

```powershell
$env:DKG_PQC_PASSPHRASE = "<current>"
$env:DKG_PQC_NEW_PASSPHRASE = "<new>"
cargo run -- key-rekey --key .\keys\author-2026.bin `
  --out .\keys\author-2026-rekeyed.bin
```

Verify the new key ID matches, sign a test artifact, then remove the old file.
Rekeying is not a compromise response; a leaked key requires the rotation and
revocation flow above.

## 6. Suspected key compromise

1. Create and sign a revocation for the affected key immediately.
2. Apply it to every trust cache with `key-binding-revoke-trust`.
3. Publish the revocation KA (`key-binding-revoke-publish`).
4. Rotate to a new key and publish the new binding.
5. Re-verify recent bundles with `bundle-verify-online`; treat proofs created
   after the effective revocation time as invalid.
6. Preserve logs, bundle hashes and the signed revocation JSON for the incident
   record. Do not delete the old key file until the investigation is closed.

## 7. Proxy operation

```powershell
$env:DKG_BEARER_TOKEN = "<scoped-token>"
$env:DKG_PQC_PROXY_CLIENT_TOKEN = "<local-client-token>"
cargo run --release --manifest-path "..\SPEC pqc-tls-proxy-connector — Fail-Closed Hibridni TLS 1.3 & DKG Konektor\Cargo.toml" -- `
  --upstream https://<dkg-node>:9200 `
  --upstream-spki-sha256 <pin> `
  --rate-limit-per-minute 600 --audit-log
```

- Strict mode is mandatory for production; `--allow-legacy-tls` is a bounded
  migration escape hatch.
- `--allow-plaintext-upstream` is loopback dev-only and is reported as
  `plaintext_dev`.
- `/health` and `/metrics` are local endpoints; bind the listener to loopback or
  a trusted interface.
- Ctrl+C/SIGTERM drains active connections for up to 30 seconds.
- An invalid certificate is `UPSTREAM_CERT_INVALID`; a missing hybrid group is
  `PQC_HANDSHAKE_REQUIRED`. Do not confuse the two when debugging.

## 8. Two-node DKG runbook

Use two separate `DKG_HOME` directories; never point both nodes at one home.

1. Give each home distinct API and P2P ports, and enable LAN addresses when the
   nodes run on one host or LAN:

```json
{
  "apiPort": 19202,
  "listenPort": 19302,
  "lanAddressesEnabled": true
}
```

2. On Windows, grant the current user full control on a fresh home before the
   first start. Otherwise RFC-64 owner-only ACL setup fails on `rfc64-sync`:

```powershell
icacls $home /grant "$env:USERDOMAIN\$env:USERNAME:(OI)(CI)F" /T
```

3. Start both nodes with `DKG_LAN_ADDRESSES_ENABLED=1`, then connect node2 to
   node1:

```powershell
dkg connect "/ip4/127.0.0.1/tcp/19301/p2p/<node1-peer-id>"
```

4. Subscribe both nodes to the same context graph (on-demand; add `--save` to
   persist it across restarts):

```powershell
dkg subscribe "<cg>" --repair
```

5. Verify a seal from the replica. DKG syncs the anchored VM data but not the
   publisher `_meta` seal or KA lifecycle metadata, so pass the author compact
   signature explicitly:

```powershell
cargo run -- dkg-verify-online --seal .\seal.json --context-graph "<cg>" `
  --proxy http://127.0.0.1:19202 `
  --author-r 0x<32-byte-r> --author-vs 0x<32-byte-EIP-2098-vs>
```

When the replica's metadata endpoint has no KA record, the verifier falls back
to the seal-derived `_verifiable_memory/{author}/{number}` graph. Expected:
`valid: true` with the recomputed root, digest and author.

Read-only sync and verification work with unfunded fresh wallets. Publishing
from a node needs Base Sepolia ETH for gas and testnet TRAC.

## 9. Test-node hygiene

After a local DKG test:

```powershell
# Stop the node and proxy you started (do not touch a blackbox node).
dkg stop
# Remove temporary keys, proofs, bundles and trust stores from the test directory.
```

Do not change or restart the blackbox mainnet node. It is not part of the test
harness.

## 10. Failure playbook

| Symptom | First check |
|---|---|
| `PQC_HANDSHAKE_REQUIRED` | upstream offers no X25519MLKEM768; TLS version; proxy strict mode |
| `UPSTREAM_CERT_INVALID` | CA bundle, hostname, certificate validity |
| `UPSTREAM_CERT_PIN_MISMATCH` | SPKI pin vs deployed leaf key |
| `PQC_CERTIFICATE_REQUIRED` | leaf signature and SPKI algorithms are not ML-DSA |
| `RATE_LIMITED` | global budget or a runaway local client |
| `no trusted key binding` | import the wallet binding or fetch it from DKG |
| `key binding was not active` | validity window vs proof `created` |
| `revoked before this proof` | revocation `revokedAt` vs proof `created` |
| `recomputed V10 Merkle root` mismatch | wrong quads, wrong KA version, stale seal |
| `CONTEXT_GRAPH_READ_AUTHORITY_UNAVAILABLE` | DKG chain/metadata health, not the proof |
| `publisherPrivateKey` / `publisherAddress` error | DKG publisher signer configuration |

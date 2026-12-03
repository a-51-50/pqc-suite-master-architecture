# ADR 0001 — Three separate projects, not a monorepo

Status: accepted
Date: 2026-12-03

## Context

The original master document proposed a Rust workspace with four module
folders. The user explicitly requires three distinct projects, each in its own
folder, and does not want them merged. The master document is also an
architecture/handoff artifact, not a runtime module.

## Decision

- Keep three independent top-level projects:
  1. master architecture + `pqc-suite-doctor`;
  2. `pqc-dkg-signer`;
  3. `pqc-tls-proxy-connector`.
- Each code project has its own `Cargo.toml`, lockfile and target.
- No shared Cargo workspace, no path dependency between the signer and the
  proxy.
- The master doctor discovers and inspects the other two as external projects.
- If a shared crate is needed later, publish it as a versioned dependency rather
  than adding a path dependency across the three folders.

## Consequences

- Slightly more dependency duplication and separate release cadences.
- Clear ownership, independent tests, and no accidental coupling.
- The doctor can enforce the separation mechanically.

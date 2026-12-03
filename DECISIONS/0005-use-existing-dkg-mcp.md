# ADR 0005 — Use the existing DKG MCP server

Status: accepted
Date: 2026-12-03

## Context

OriginTrail DKG V10 already ships `@origintrail-official/dkg-mcp`, a 33-tool MCP
server over stdio that drives the local DKG daemon. The original proxy spec
mixed MCP connection with HTTP/TLS proxying and implied a second tool surface.

## Decision

- Do not reimplement DKG MCP tools in this suite.
- Keep the existing DKG MCP server and point its `DKG_API`/`DKG_TOKEN` at the
  local proxy when the upstream is remote.
- The proxy is a transport/auth edge; it forwards `/api/*` and `/.well-known/*`
  only.
- If an MCP-specific PQC policy is needed later, add a thin MCP gateway that
  composes the existing server; do not fork the 33-tool surface.

## Consequences

- No duplicated tool schemas and no tool-surface drift.
- MCP clients keep working with the DKG ecosystem.
- The proxy remains small and testable.

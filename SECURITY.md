# Security Policy

## Security Model

Coevon is designed as a **local-first** engineering workbench:
- `coevon first-map`, `where`, `impact`, `anchors`, and `build --html` run **100% offline** with zero LLM calls and zero telemetry.
- Git mutations are **never** executed silently (`commit`, `stash`, `reset`, and `rebase` require explicit user confirmation).
- Agent subprocesses run in isolated Git worktrees with role-based file ownership checks and credential redaction in logs/receipts.

## Reporting a Vulnerability

If you discover a security vulnerability (for example: path traversal, command injection in CLI/MCP/agent adapters, credential leakage, or sandbox/worktree escape), please **do not** open a public issue.

Instead, report it privately via **GitHub Security Advisories** on [`rockpunkgod/coevon`](https://github.com/rockpunkgod/coevon/security/advisories/new) with:
- A clear description of the vulnerability and affected component (`archmap-cli`, `archmap-host`, a desktop window in `win/` or `desktop/`, MCP server, etc.).
- Minimal reproduction steps or proof-of-concept.
- Potential impact and any suggested remediation.

We will acknowledge receipt within 72 hours and coordinate a fix and disclosure timeline with you.

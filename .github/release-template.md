# ClipClaw v0.1.0

The clipboard harness for agents.

ClipClaw captures clipboard context locally, structures it into stable bundles, applies basic safety checks, and exports it to agent-friendly formats for workflows around Claude Code, Codex-style tools, and other terminal agents.

## Highlights

- Cross-platform Rust CLI for macOS, Windows, and Linux
- Local-first clipboard capture, item history, and context bundles
- JSON and Markdown export paths for agent-ready handoff
- Built-in redaction helpers for emails, phone numbers, and secret-like content
- GitHub Releases install flow for users without a Rust toolchain
- Agent-readable skill wrapper for reusable harness workflows

## Install

### macOS / Linux

```bash
curl -fsSL https://raw.githubusercontent.com/mgt19888/ClipClaw/main/scripts/install.sh | bash
```

### Windows PowerShell

```powershell
irm https://raw.githubusercontent.com/mgt19888/ClipClaw/main/scripts/install.ps1 | iex
```

## Quickstart

```bash
clipclaw grab
clipclaw list --limit 5
clipclaw bundle create bugfix-session --target claude
clipclaw bundle add <bundle-id> last:3 --role evidence
clipclaw bundle export <bundle-id> --format markdown --target claude --stdout
```

## Notes

- ClipClaw is local-first by default; review exported context before sending it to any external agent or service.
- Linux prebuilt binaries currently target `x86_64`; other Linux targets can build from source.
- Contributor setup and skill installation details are documented in `docs/installation.md`.

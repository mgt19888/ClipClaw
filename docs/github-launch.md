# GitHub Launch Kit

This file contains the copy and metadata needed to publish ClipClaw cleanly on GitHub.

## Recommended positioning

**Recommended angle**

ClipClaw is not a generic clipboard manager. It is a clipboard harness for agents.

That positioning should stay consistent across the GitHub About box, release notes, README, and future launch posts.

## GitHub repository metadata

### Recommended About description

Use this in the GitHub repository About field:

> The clipboard harness for agents. Capture, bundle, redact, and export clipboard context for Claude Code, Codex-style tools, and terminal agents.

### Short alternatives

If you want shorter variants:

1. The clipboard harness for agents.
2. Capture and export clipboard context for terminal agents.
3. Local-first clipboard context bundles for Claude Code and beyond.

### Suggested website

If you do not have a project website yet, leave the website field empty.
The GitHub Releases page is enough for v0.1.0.

### Suggested topics

Use these GitHub topics:

- `agent`
- `ai-agent`
- `clipboard`
- `cli`
- `rust`
- `developer-tools`
- `context-engineering`
- `claude-code`
- `codex`
- `local-first`

## Release recommendation

### Recommended release title

> ClipClaw v0.1.0 — The clipboard harness for agents

### Recommended tag

> `v0.1.0`

### Recommended release body

```md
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
```

## Chinese launch copy

If you want a Chinese announcement for X, 即刻, or朋友圈, use this as a starting point:

> 我把 `ClipClaw` 开源了。  
> 它不是一个通用剪贴板管理器，而是一个面向 Agent 的 clipboard harness。  
> 你复制的报错、日志、代码片段、链接和笔记，可以先在本地被结构化、脱敏、打包，再交给 Claude Code、Codex 风格工具或其他终端 Agent。  
> 目标很简单：让“给 Agent 喂上下文”这件事，变得更稳定、更安全、更容易接入。  
> GitHub: `mgt19888/ClipClaw`

## Launch-day checklist

Before publishing the first release:

- confirm `README.md` and `README.zh-CN.md` render correctly on GitHub
- confirm `.github/workflows/ci.yml` passes on the default branch
- push tag `v0.1.0`
- verify release assets are uploaded for all supported targets
- test one install flow from the GitHub Release page
- paste the final release body from `.github/release-template.md`

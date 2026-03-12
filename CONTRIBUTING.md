# Contributing to ClipClaw

Thanks for helping build ClipClaw.

ClipClaw is a clipboard harness for agents, so good contributions usually make the product more predictable, more local-first, and easier for other tools to adopt.

## What to optimize for

Please keep ClipClaw:

- small in surface area
- stable in command behavior
- local-first by default
- composable from scripts and other agents
- safe around sensitive clipboard content

If a change makes ClipClaw feel more like a generic clipboard manager or a heavy orchestration layer, it is probably moving away from the core.

## Local development

### Prerequisites

- Rust `1.88+`
- macOS: `pbpaste` is available by default
- Windows: PowerShell clipboard access is used by default
- Linux: install one of `wl-clipboard`, `xclip`, or `xsel`

### Common commands

```bash
cargo fmt
cargo test
cargo build
```

For sandboxed local runs, set a workspace-local data directory:

```bash
export CLIPCLAW_DATA_DIR=./clipclaw-data
```

## Contribution guidelines

- Keep command semantics explicit and reviewable.
- Prefer evolving the schema and contracts before adding new integrations.
- Update `README.md`, `README.zh-CN.md`, and `docs/installation.md` when install or user-facing flows change.
- Add or update tests when changing storage, export, or policy behavior.
- Keep docs aligned with the Rust implementation, not older planning artifacts.

## Good first areas

- export templates for Claude Code, Codex, and similar agents
- policy and redaction improvements
- storage reliability and bundle ergonomics
- release and install polish for cross-platform users

## Pull requests

A strong pull request usually includes:

- a focused scope
- updated docs when needed
- passing `cargo test`
- a short note about user-visible behavior changes

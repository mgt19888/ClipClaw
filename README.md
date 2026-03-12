# ClipClaw

[![CI](https://github.com/mgt19888/ClipClaw/actions/workflows/ci.yml/badge.svg)](https://github.com/mgt19888/ClipClaw/actions/workflows/ci.yml)
[![Release](https://github.com/mgt19888/ClipClaw/actions/workflows/release.yml/badge.svg)](https://github.com/mgt19888/ClipClaw/actions/workflows/release.yml)
[![Latest Release](https://img.shields.io/github/v/release/mgt19888/ClipClaw)](https://github.com/mgt19888/ClipClaw/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

> The clipboard harness for agents.
>
> Capture context from the clipboard, structure it safely, and hand it to any agent through a stable interface.

[中文说明](README.zh-CN.md)

## Install

### For users

Most users should install a prebuilt binary from GitHub Releases. You do **not** need Rust.

#### macOS / Linux

```bash
curl -fsSL https://raw.githubusercontent.com/mgt19888/ClipClaw/main/scripts/install.sh | bash
```

#### Windows PowerShell

```powershell
irm https://raw.githubusercontent.com/mgt19888/ClipClaw/main/scripts/install.ps1 | iex
```

### For contributors

If you want to build from source:

```bash
cargo install --path . --locked
```

See `docs/installation.md` for full install and skill setup details.

## Why ClipClaw

The next generation of agent products will not win on model quality alone.
They will win on how well they shape the environment around the model: inputs, tools, safety rails, feedback loops, and interfaces.

That is the harness layer.

ClipClaw starts from one of the highest-signal inputs in real workflows: the clipboard.
People copy logs, stack traces, code snippets, links, tables, prompts, customer messages, and notes all day long. But agents usually receive that context in a messy, manual, and unsafe way.

ClipClaw turns that raw flow into a clean product surface:

- Capture clipboard content locally
- Classify and normalize it
- Detect and redact sensitive data
- Package it into a stable `Context Bundle`
- Export it to any agent via CLI, file, or local protocol

This is not a clipboard manager.
This is a clipboard ingestion layer for agent harnesses.

## Product Thesis

ClipClaw is built on one simple belief:

**the clipboard is the missing context bus between humans and agents.**

A good harness does not try to be magical.
It makes context:

- easier to capture
- safer to pass around
- easier to audit
- easier to integrate
- easier for agents to consume correctly

If the future is `Humans steer. Agents execute.`, then the clipboard is one of the fastest ways humans steer.

## What We’re Building

ClipClaw is a local-first CLI for turning copied content into agent-ready context.

### Core jobs

- **Capture** — read the current clipboard or stdin
- **Normalize** — identify content type like `text`, `url`, `code`, `json`, `table`, `markdown`
- **Protect** — detect secrets, emails, phone numbers, and risky content
- **Bundle** — group multiple clipboard items into a single task context
- **Export** — emit JSON or Markdown for Codex, Claude, ChatGPT, or any custom harness

### Main workflow

```bash
clipclaw grab
clipclaw list
clipclaw bundle create bugfix-session
clipclaw bundle add last:3
clipclaw bundle export --target codex --format markdown
```

### Claude Code workflow

```bash
clipclaw grab --stdin
clipclaw redact <item-id> --policy mask --apply
clipclaw bundle create claude-session --target claude-code
clipclaw bundle add <bundle-id> last --role evidence
clipclaw bundle export <bundle-id> --format markdown --stdout
```

## Why This Is a Harness Product

ClipClaw is harness-first in both product design and implementation.

### 1. Environment over magic

We are not building an agent that guesses everything for you.
We are building the environment around the agent so it performs better with better context.

### 2. Stable protocol over sticky UI

The core product is not a window.
The core product is a stable interface that other agents and tools can consume.

### 3. Local-first by default

Clipboard content is often sensitive.
Capture, storage, filtering, and export should work locally first.

### 4. Safe before smart

Before context reaches an agent, it should be checked, labeled, and optionally redacted.

### 5. Backward-compatible contracts

The long-term asset is the schema and protocol surface, not just a command list.

## Design Principles

### Humans steer, agents execute

Humans decide what matters.
ClipClaw helps agents receive that intent in a clean, structured form.

### Small surface, high leverage

We want a tiny product that fits into many workflows.
One CLI. One schema. Many integrations.

### Structure beats raw paste

A copied stack trace, a doc URL, and a code block should not be treated as the same thing.
ClipClaw adds type, metadata, safety, and packaging.

### Composable by default

Every capability should be scriptable and usable from other tools.

## Who It’s For

ClipClaw is designed for:

- developers using Codex, Claude, ChatGPT, Cursor, or terminal agents
- researchers collecting fragments from many sources
- writers building source bundles before prompting
- tool builders who want a reliable context ingestion layer

## What It Is Not

ClipClaw is not:

- a generic clipboard history app
- a cloud sync service
- a heavy agent orchestration platform
- a knowledge base
- a GUI-first productivity suite

Those can come later if they strengthen the harness.
They are not the core.

## Claude Code Fit

ClipClaw is being shaped to work well with terminal-native agents, especially Claude Code.

That means the CLI stays:

- local-first
- stdout-first
- friendly to `--json` automation
- easy to review before sending context onward

See `docs/integrations/claude-code.md` for the current integration direction.

There is also an agent-readable skill wrapper at `skills/clipclaw-harness/SKILL.md` so the CLI can be consumed as a reusable harness skill.

## Current CLI Surface

### Capture

```bash
clipclaw grab
clipclaw list --limit 20
clipclaw show <item-id>
```

### Export

```bash
clipclaw export <item-id> --format json
clipclaw export <item-id> --format markdown --stdout
```

### Bundle

```bash
clipclaw bundle create <name> --target claude
clipclaw bundle add <bundle-id> last:3 --role evidence
clipclaw bundle show <bundle-id>
clipclaw bundle export <bundle-id> --format markdown --target claude --stdout
```

### Safety

```bash
clipclaw redact <item-id> --policy mask
clipclaw doctor
```

## The Core Contract: Context Bundle

Everything revolves around a small, stable schema.

A `ClipboardItem` stores:

- content
- content type
- source metadata
- capture time
- hash
- tags
- sensitivity level
- applied transforms

A `ContextBundle` stores:

- bundle metadata
- target agent
- references to clipboard items
- roles like `primary`, `reference`, `evidence`, and `instruction`
- policy findings and export status

This is the real product surface.
If the contract is good, ClipClaw can power many agent workflows without becoming bloated.

See:

- `docs/context-bundle-schema.md`
- `docs/cli-commands.md`
- `docs/clipclaw-cli-prd.md`
- `docs/harness-architecture.md`

## Development Philosophy

We are building ClipClaw as a harness, not just branding it that way.

That means:

- define the context contract before implementing integrations
- keep the command surface small and stable
- make safety checks part of the default flow
- optimize for easy adoption by other tools
- design for backward compatibility from day one
- prefer explicit workflows over hidden automation in v0

## Current Status

ClipClaw is now a working Rust CLI foundation for agent-oriented clipboard workflows.

The repository already includes:

- cross-platform clipboard capture for macOS, Windows, and Linux
- local-first item storage and context bundles
- JSON and Markdown export paths
- basic redaction and sensitivity detection
- GitHub Releases install scripts for non-Rust users
- CI, tag-based release automation, and an agent-readable skill wrapper

Next up:

- tighten target-specific export templates for Claude Code and Codex-style workflows
- expand policy controls and bundle metadata without widening the CLI surface
- add more coverage around storage, export, and install paths
- explore a thin local protocol layer only after the CLI contract is stable

## Long-Term Direction

ClipClaw can evolve in layers:

### v0.1

- shipping today: local CLI
- clipboard capture and local history
- bundle creation and export
- JSON and Markdown outputs
- basic policy checks

### v0.2

- richer bundle roles and export templates
- better type detection, truncation, and deduplication
- stronger policy controls and safer defaults
- deeper Claude Code / Codex workflow polish

### v0.3

- local HTTP API or MCP-compatible layer
- lightweight integration SDK
- richer automation around the same stable context contract

The goal is not to become bigger.
The goal is to become the default clipboard harness that agents can trust.

## Contributing

The best contributions are the ones that keep ClipClaw:

- small
- stable
- local-first
- composable
- safe

If you want to help, start with the contract, the CLI ergonomics, or the policy model.
See `CONTRIBUTING.md` for workflow details and `SECURITY.md` for vulnerability reporting.

## Vision

There will be many agents.
There will be many models.
There will be many shells, apps, and interfaces.

What they will all still need is clean context.

ClipClaw is built to be that layer.

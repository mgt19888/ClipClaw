# Claude Code Integration Notes

## Why this matters

ClipClaw should not become a generic clipboard app.
It should stay useful as an input harness for terminal-native agents, especially Claude Code.

That means the CLI should optimize for:

- local-first operation
- stdout-first exports
- stable `--json` output for automation
- markdown export for human-reviewed agent context
- small composable commands that fit inside shell workflows

## Current integration shape

ClipClaw already supports a Claude Code-friendly flow:

```bash
clipclaw grab
clipclaw list --json
clipclaw redact <item-id> --policy mask --apply
clipclaw bundle create bugfix-session --target claude-code
clipclaw bundle add <bundle-id> last --role evidence
clipclaw bundle export <bundle-id> --format markdown --stdout
```

## Recommended usage patterns

### 1. Human-reviewed context handoff

Use ClipClaw to capture and clean context, then export Markdown and paste it into a Claude Code session.

### 2. Scripted context preparation

Use `--json` to let another wrapper script or harness decide what to pass into Claude Code.

### 3. Terminal incident workflow

Capture logs from stdin:

```bash
cat failing.log | clipclaw grab --stdin --tag incident
```

Then bundle and export:

```bash
clipclaw bundle create incident-fix --target claude-code
clipclaw bundle add <bundle-id> last --role evidence
clipclaw bundle export <bundle-id> --format markdown --stdout
```

## Design guardrails

To stay aligned with Claude Code workflows, ClipClaw should continue to prefer:

- explicit user selection over hidden automation
- compact bundles over noisy context dumps
- safe export defaults over convenience shortcuts
- protocol stability over custom one-off integrations

## Future work

- add a dedicated `claude-code` export profile
- add machine-readable policy summaries for wrappers
- expose the same workflow through a local HTTP surface
- add MCP support only after the CLI contract is stable

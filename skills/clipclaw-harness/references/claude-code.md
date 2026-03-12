# Claude Code Usage

ClipClaw fits Claude Code best when used as a local preparation step.

## Preferred pattern

1. Capture clipboard or stdin content
2. Inspect and redact if needed
3. Build a small bundle
4. Export Markdown to stdout
5. Feed that context into the Claude Code session

## Why Markdown first

For terminal-native agent workflows, Markdown is easy to inspect before handoff and keeps the human in the loop.

## Why JSON still matters

If you later wrap Claude Code with a shell script or another harness, JSON makes ClipClaw machine-readable.

## Recommended target label

When building a Claude Code-specific bundle, use:

```bash
clipclaw bundle create <name> --target claude-code
```

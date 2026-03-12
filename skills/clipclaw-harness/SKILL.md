---
name: clipclaw-harness
description: Use when you need to capture clipboard content, inspect recent copied context, redact sensitive data, bundle multiple items, or export agent-ready Markdown/JSON context for terminal agents such as Claude Code. Trigger when the user mentions clipboard context, copied logs, copied code, prompt context bundles, redaction before sending to an agent, or wants to prepare local context for an agent run.
---

# ClipClaw Harness Skill

Use this skill when the task is not “answer from existing chat context,” but “prepare better local context for an agent.”

ClipClaw is a local CLI harness that captures clipboard or stdin content, detects basic risk, stores local history, and exports context as Markdown or JSON.

## When to use

Use this skill when the user wants to:

- turn copied text, logs, code, or links into agent-ready context
- inspect recent clipboard captures
- redact sensitive information before handing context to an agent
- create a bundle for a bugfix, research task, or writing session
- export structured context for Claude Code or another terminal agent

## Preconditions

Before using this skill:

1. Confirm `clipclaw` is available in the current repo or environment.
2. Prefer local, explicit workflows.
3. Prefer Markdown for human-reviewed handoff and JSON for scripted use.
4. If content may contain secrets, run redaction before export.

## Core workflow

### 1. Capture

Use one of:

```bash
clipclaw grab
clipclaw grab --stdin
```

### 2. Inspect

Use one of:

```bash
clipclaw list --limit 10
clipclaw show <item-id>
clipclaw list --json
```

### 3. Redact if needed

Use one of:

```bash
clipclaw redact <item-id> --policy warn
clipclaw redact <item-id> --policy mask --apply
```

### 4. Bundle context

```bash
clipclaw bundle create <name> --target claude-code
clipclaw bundle add <bundle-id> last --role evidence
clipclaw bundle add <bundle-id> last:3 --role context
```

### 5. Export for the agent

For direct agent handoff, prefer:

```bash
clipclaw bundle export <bundle-id> --format markdown --stdout
```

For automation or wrappers, prefer:

```bash
clipclaw bundle export <bundle-id> --format json --stdout
```

## Recommended defaults

- For interactive terminal agents: use Markdown export
- For wrappers or orchestration: use JSON export
- For risky content: use `redact --policy mask --apply`
- For noisy tasks: keep bundles small and role-labeled

## Guardrails

- Do not auto-export raw sensitive content without checking detections
- Do not dump too many unrelated items into one bundle
- Do not treat ClipClaw as a generic clipboard manager; use it as a context harness
- Prefer explicit item selection over hidden heuristics

## References

Read these only if needed:

- For command and workflow examples: `references/cli-workflows.md`
- For schema and export shape: `references/context-contract.md`
- For Claude Code-specific usage: `references/claude-code.md`

## Script helper

If you need a deterministic helper for “capture recent context and export it,” use:

- `scripts/export-last-bundle.sh`

# ClipClaw CLI Foundation Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Build the first working version of ClipClaw CLI that can capture clipboard content, store it locally, group items into bundles, and export structured context for agents.

**Architecture:** Start with a single-process local CLI application. Use a thin command layer, a small domain model around `ClipboardItem` and `ContextBundle`, SQLite for persistence, and deterministic exporters for JSON and Markdown. Keep the system local-first and avoid background daemons until the core command workflow is stable.

**Tech Stack:** TypeScript, Node.js, a CLI framework such as `commander` or `cac`, SQLite, and `zod` for schema validation.

---

### Task 1: Initialize repository structure

**Files:**
- Create: `package.json`
- Create: `tsconfig.json`
- Create: `.gitignore`
- Create: `src/cli.ts`
- Create: `src/index.ts`

**Step 1: Initialize project metadata**

Create `package.json` with CLI entry point, scripts for build and test, and placeholders for dependencies.

**Step 2: Add TypeScript config**

Create `tsconfig.json` with a minimal Node-targeted configuration and `src` as input.

**Step 3: Add ignore rules**

Create `.gitignore` for `node_modules`, build output, SQLite files, and local config.

**Step 4: Add CLI bootstrap**

Create `src/cli.ts` to register commands and `src/index.ts` to start the program.

### Task 2: Define core domain schema

**Files:**
- Create: `src/domain/clipboard-item.ts`
- Create: `src/domain/context-bundle.ts`
- Create: `src/domain/types.ts`
- Test: `tests/domain/schema.test.ts`

**Step 1: Write the failing schema test**

Add tests that validate required fields, allowed enums, and bundle references.

**Step 2: Implement minimal schema objects**

Define `ClipboardItem`, `ContextBundle`, and enum-like types using `zod`.

**Step 3: Run tests to verify pass**

Run the domain test file only.

### Task 3: Add local persistence

**Files:**
- Create: `src/storage/database.ts`
- Create: `src/storage/migrations/001_init.sql`
- Create: `src/storage/clipboard-repository.ts`
- Create: `src/storage/bundle-repository.ts`
- Test: `tests/storage/repository.test.ts`

**Step 1: Write repository tests**

Cover insert, get by id, list recent items, create bundle, and add bundle item.

**Step 2: Create database bootstrap**

Initialize SQLite connection and ensure migration runs on first launch.

**Step 3: Implement repositories**

Add methods that map DB rows to domain objects.

**Step 4: Run repository tests**

Verify create/read/list behavior in isolation.

### Task 4: Implement clipboard capture

**Files:**
- Create: `src/services/capture-service.ts`
- Create: `src/platform/clipboard.ts`
- Test: `tests/services/capture-service.test.ts`

**Step 1: Write capture tests**

Test capture from injected clipboard provider and capture from stdin mode.

**Step 2: Implement platform adapter**

Add macOS clipboard read support behind a simple interface.

**Step 3: Implement capture service**

Read raw content, detect basic type, compute hash, and persist item.

### Task 5: Implement list and show commands

**Files:**
- Modify: `src/cli.ts`
- Create: `src/commands/list-command.ts`
- Create: `src/commands/show-command.ts`
- Test: `tests/commands/list-command.test.ts`

**Step 1: Add command tests**

Verify list formatting, `--json`, and show-by-id behavior.

**Step 2: Add command handlers**

Wire repositories to CLI output.

**Step 3: Run focused command tests**

Confirm list/show behavior only.

### Task 6: Implement bundle workflow

**Files:**
- Modify: `src/cli.ts`
- Create: `src/services/bundle-service.ts`
- Create: `src/commands/bundle-create-command.ts`
- Create: `src/commands/bundle-add-command.ts`
- Create: `src/commands/bundle-show-command.ts`
- Test: `tests/services/bundle-service.test.ts`

**Step 1: Write bundle workflow tests**

Cover create bundle, add `last`, add `last:3`, and add explicit item id.

**Step 2: Implement bundle service**

Resolve item references and create stable bundle membership records.

**Step 3: Wire CLI commands**

Expose bundle subcommands from the root CLI.

### Task 7: Implement exporters

**Files:**
- Create: `src/exporters/json-exporter.ts`
- Create: `src/exporters/markdown-exporter.ts`
- Create: `src/commands/export-command.ts`
- Create: `src/commands/bundle-export-command.ts`
- Test: `tests/exporters/exporters.test.ts`

**Step 1: Write exporter tests**

Validate JSON shape and Markdown structure against the documented schema.

**Step 2: Implement exporters**

Keep export deterministic and avoid agent-specific behavior beyond light formatting differences.

**Step 3: Add CLI wiring**

Support `--format`, `--target`, `--stdout`, and file output.

### Task 8: Add basic redaction

**Files:**
- Create: `src/services/redaction-service.ts`
- Create: `src/security/detectors.ts`
- Create: `src/commands/redact-command.ts`
- Test: `tests/security/redaction-service.test.ts`

**Step 1: Write detector tests**

Cover token-like strings, emails, phone numbers, and password-like labels.

**Step 2: Implement detectors**

Return sensitivity level and detections list.

**Step 3: Add redact command**

Support dry-run by default and write-back on `--apply`.

### Task 9: Add doctor and config support

**Files:**
- Create: `src/config/config.ts`
- Create: `src/commands/doctor-command.ts`
- Create: `src/commands/config-command.ts`
- Test: `tests/commands/doctor-command.test.ts`

**Step 1: Add config loader**

Resolve defaults for storage path, export target, and ignore apps.

**Step 2: Implement doctor checks**

Validate clipboard access, DB availability, and writable directories.

**Step 3: Add config commands**

Support `get` and `set` for a minimal config surface.

### Task 10: Write usage docs and verify workflow

**Files:**
- Create: `README.md`
- Modify: `docs/clipclaw-cli-prd.md`
- Modify: `docs/context-bundle-schema.md`
- Modify: `docs/cli-commands.md`

**Step 1: Write quickstart**

Document install, first capture, bundle workflow, and export examples.

**Step 2: Run the happy-path flow**

Verify `grab -> list -> bundle create -> bundle add -> bundle export` manually.

**Step 3: Clean up docs**

Ensure examples and command names match the implementation exactly.

### Task 11: Prepare v0.2 follow-up backlog

**Files:**
- Create: `docs/plans/next-steps.md`

**Step 1: Capture deferred work**

List HTTP server, MCP support, background capture daemon, richer content typing, and connector templates.

**Step 2: Prioritize by risk and leverage**

Separate “enables integrations” from “nice to have” features.

Plan complete and saved to `docs/plans/2026-03-11-clipclaw-cli-foundation.md`. Two execution options:

**1. Subagent-Driven (this session)** - I dispatch fresh subagent per task, review between tasks, fast iteration

**2. Parallel Session (separate)** - Open new session with executing-plans, batch execution with checkpoints

Which approach?

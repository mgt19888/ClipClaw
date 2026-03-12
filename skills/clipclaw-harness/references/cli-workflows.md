# CLI Workflows

## Quick bugfix workflow

```bash
clipclaw grab --stdin --tag bugfix
clipclaw list --limit 5
clipclaw redact <item-id> --policy mask --apply
clipclaw bundle create bugfix-session --target claude-code
clipclaw bundle add <bundle-id> <item-id> --role evidence
clipclaw bundle export <bundle-id> --format markdown --stdout
```

## Research workflow

```bash
clipclaw grab --tag research
clipclaw grab --tag research
clipclaw list --limit 10
clipclaw bundle create research-session --target generic
clipclaw bundle add <bundle-id> last:3 --role reference
clipclaw bundle export <bundle-id> --format json --stdout
```

## Minimal command meanings

- `grab`: ingest clipboard or stdin into local history
- `list`: inspect recent items quickly
- `show`: inspect one item deeply
- `redact`: preview or apply masking policy
- `bundle create`: create a task-scoped context package
- `bundle add`: attach item(s) to a bundle with role labels
- `bundle export`: emit final context for an agent

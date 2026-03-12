# Context Contract

ClipClaw's exported context should be treated as a stable harness surface.

## Clipboard item fields

A typical item includes:

- `id`
- `content`
- `content_type`
- `source_app`
- `source_title`
- `captured_at`
- `hash`
- `language`
- `sensitivity`
- `tags`
- `detections`
- `transforms`

## Bundle intent

A bundle is a task-scoped context package.

Use bundle item roles like:

- `evidence`
- `reference`
- `context`
- `instruction`
- `primary`

## Export rules

- Use Markdown when a human or agent will read the bundle directly
- Use JSON when another tool will parse the result
- Prefer masked content over raw sensitive content

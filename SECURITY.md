# Security Policy

ClipClaw handles clipboard content, which can include secrets, tokens, private notes, and customer data.
Please report security issues responsibly.

## What to report

Please report vulnerabilities such as:

- secret or token leakage
- unsafe export of sensitive clipboard content
- command injection or path traversal
- insecure local storage behavior
- privilege escalation or unintended network exfiltration

## How to report

Please do **not** post sensitive exploit details in a public GitHub issue.

Use GitHub's private vulnerability reporting for this repository if it is enabled.
If private reporting is not available yet, open a minimal public issue without exploit details and request a private contact channel.

## What to include

Helpful reports include:

- affected command or workflow
- platform and OS version
- ClipClaw version
- reproduction steps
- expected behavior vs. actual behavior
- whether secrets or private data may be exposed

## Scope and expectations

ClipClaw is local-first and aims to keep clipboard processing on-device by default.
That said, no security guarantee is absolute.
Please review exported context before sending it to any external agent or service.

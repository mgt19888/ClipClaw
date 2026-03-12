# Installation

## Install for users

Most users should install a prebuilt binary from GitHub Releases.
You do **not** need Rust for this path.

### macOS / Linux

```bash
curl -fsSL https://raw.githubusercontent.com/mgt19888/ClipClaw/main/scripts/install.sh | bash
```

To install a specific version:

```bash
curl -fsSL https://raw.githubusercontent.com/mgt19888/ClipClaw/main/scripts/install.sh | bash -s -- v0.1.0
```

### Windows PowerShell

```powershell
irm https://raw.githubusercontent.com/mgt19888/ClipClaw/main/scripts/install.ps1 | iex
```

## Supported prebuilt targets

Current release automation is designed for:

- macOS `x86_64`
- macOS `aarch64`
- Linux `x86_64`
- Windows `x86_64`

If your platform is not covered yet, use the contributor/source install path below.

## Verify the CLI

```bash
clipclaw --version
clipclaw doctor
```

## PATH notes

The install scripts place the binary in a user-local directory by default:

- macOS / Linux: `~/.local/bin`
- Windows: `$HOME\.local\bin`

If `clipclaw` is not found after installation, add that directory to your `PATH` and reopen your shell.

## Install for contributors

If you are developing ClipClaw or want to build from source, use the Rust path.

### Prerequisites

- Rust `1.88+`
- macOS: `pbpaste` is available by default
- Windows: PowerShell clipboard access is used by default
- Linux: install one of `wl-clipboard`, `xclip`, or `xsel`

### macOS / Linux

```bash
./scripts/install-cli.sh
```

### Windows PowerShell

```powershell
./scripts/install-cli.ps1
```

### Plain cargo

```bash
cargo install --path . --locked
```

## Optional: choose a custom local data directory

ClipClaw stores local data under the user data directory by default.
For development or sandboxed runs, override it with:

```bash
export CLIPCLAW_DATA_DIR=./clipclaw-data
```

## Install the skill wrapper

### Codex-style skill directory

```bash
./scripts/install-skill.sh codex
```

### Local agents-style skill directory

```bash
./scripts/install-skill.sh agents
```

### Custom skill directory

```bash
./scripts/install-skill.sh path /path/to/skills
```

On Windows PowerShell:

```powershell
./scripts/install-skill.ps1 codex
./scripts/install-skill.ps1 path C:\path\to\skills
```

## First-run quickstart

```bash
clipclaw grab --stdin <<'EOF'
TypeError: cannot read property 'x' of undefined
EOF

clipclaw list --limit 5
clipclaw bundle create bugfix-session --target claude-code
clipclaw bundle add <bundle-id> last --role evidence
clipclaw bundle export <bundle-id> --format markdown --stdout
```

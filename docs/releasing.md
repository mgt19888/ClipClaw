# Releasing ClipClaw

## Release goal

End users should install prebuilt binaries from GitHub Releases.
Rust is only required for contributors and maintainers.

## Recommended release flow

1. Update version in `Cargo.toml`
2. Commit changes
3. Create and push a tag like `v0.1.0`
4. Let GitHub Actions build release artifacts
5. Publish the GitHub Release notes

## Published assets

Current automation targets these assets:

- `clipclaw-x86_64-apple-darwin.tar.gz`
- `clipclaw-aarch64-apple-darwin.tar.gz`
- `clipclaw-x86_64-unknown-linux-gnu.tar.gz`
- `clipclaw-x86_64-pc-windows-msvc.zip`

## User installation paths

- macOS / Linux: `curl -fsSL <install.sh> | bash`
- Windows: `irm <install.ps1> | iex`
- Manual: download the correct asset from the GitHub Release page

## Contributor path

Contributors can still use:

```bash
cargo install --path . --locked
```

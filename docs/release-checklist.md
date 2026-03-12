# Release Checklist

## Before tagging

- [ ] `cargo test` passes locally
- [ ] `cargo build` passes locally
- [ ] `README.md` install commands are correct
- [ ] `README.zh-CN.md` install commands are correct
- [ ] `docs/installation.md` matches the current release flow
- [ ] `CHANGELOG.md` includes the release summary
- [ ] `scripts/install.sh` points to the correct GitHub repository
- [ ] `scripts/install.ps1` points to the correct GitHub repository
- [ ] Target artifacts listed in `docs/releasing.md` are still accurate

## Tag and release

- [ ] Create a release tag like `v0.1.0`
- [ ] Push the tag to GitHub
- [ ] Confirm `.github/workflows/release.yml` finishes successfully
- [ ] Confirm all release assets are uploaded
- [ ] Confirm install scripts work against the new release

## After release

- [ ] Test `clipclaw --version`
- [ ] Test `clipclaw doctor`
- [ ] Test one end-to-end bundle export workflow
- [ ] Publish or edit GitHub Release notes if needed

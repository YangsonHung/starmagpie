# Contributing to StarMagpie

StarMagpie is a Rust desktop application for macOS. Before contributing, read the [README](README.md), [code of conduct](CODE_OF_CONDUCT.md) and [security policy](SECURITY.md). Report security issues privately.

## Local development

Use macOS 14 or later with Apple's Command Line Tools, stable Rust, Cargo, rustfmt and Clippy. The root [Cargo.toml](Cargo.toml) defines the application. Use `cargo run --locked` to start it. Choose **Open Local Library** to work offline with synthetic data.

Run these checks from the repository root.

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked
```

For changes to interactive behavior, use the [UI checklist](docs/features/library.md). Keep tests offline with the mock GitHub transport, in-memory credentials and a temporary or in-memory database. The [archive fixture](tests/archive-v1.json) contains synthetic data. Avoid opening personal exports in tests.

## Pull requests

1. Fork the repository and create a branch from `main`. Keep each pull request focused.
2. Follow the [architecture and data contracts](docs/architecture.md). Keep network requests off the UI thread and tokens in Keychain. Keep Cargo.lock in sync with dependency changes.
3. Add or update coverage for affected behavior, particularly authentication, sync failures, archive merging, filtering, sorting and localization.
4. Change both Fluent catalogs in `locales/` for user-facing strings. Update both READMEs when behavior, installation, contribution or licensing changes.
5. Run the checks and complete the pull request template. Only attach screenshots and logs with credentials and personal data removed.

When filing a bug, include the macOS version, CPU architecture, app version or commit, steps to reproduce, and expected and actual results. Include `rustc --version` for source builds.

## Building packages

Run `./scripts/package-unsigned.sh` on macOS. It uses Cargo, the icon set in `macos/AppIcon.iconset/` and [Info.plist](macos/Info.plist). The application version comes from Cargo.toml and the build number from `CFBundleVersion`. The output under `dist/<version>/` is specific to the build machine's architecture. Check the DMG, ZIP and checksums before distribution.

The app has an ad-hoc signature. The project does not use Developer ID signing or Apple notarization. Never commit certificates, provisioning profiles or signing credentials.

## Maintainer release workflow

Build and publish on the Mac whose architecture you intend to distribute. Install the GitHub CLI and sign in with write access to the repository at `origin`. Add a `## v<version> - YYYY-MM-DD` section to [CHANGELOG.md](CHANGELOG.md) with the release notes.

Run the interactive script with a three-component semantic version and a positive build number.

```sh
./scripts/release.sh <next-version> <next-build> [commit-message]
```

1. The script updates Cargo.toml, Cargo.lock and the macOS build number. It checks formatting, runs Clippy, builds the app and runs debug and release tests.
2. Review the working tree before confirming the commit. The script stages **all** changes. It builds the DMG and ZIP locally from the committed source and verifies the signature, architecture, bundle versions, archives and SHA-256 files.
3. Confirm the branch push and annotated tag. Pushing a branch or tag does not run a remote build.
4. Confirm publication. The script uses `gh release create --verify-tag` to upload the DMG, ZIP and both checksum files, then publishes the release with the matching changelog entry. Check the assets on GitHub against the local files in `dist/<version>/`.

If the upload fails, check GitHub for a draft and its existing assets before resuming. Keep the pushed tag and use the verified local packages from that commit.

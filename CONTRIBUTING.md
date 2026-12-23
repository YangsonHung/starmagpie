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

Update [CHANGELOG.md](CHANGELOG.md) and review the working tree. To prepare a release, use the following command with a three-component semantic version and a positive build number.

```sh
./scripts/release.sh <next-version> <next-build> [commit-message]
```

The script updates Cargo.toml, Cargo.lock and the macOS build number, then checks, tests and packages the app. It prompts before staging **all** changes and committing, pushing the branch, creating an annotated tag and pushing the tag. Use the package script alone for a local build.

Pushing a matching `v<version>` tag runs the [release workflow](.github/workflows/release-unsigned.yml). The workflow checks the version, tests the release build, verifies the packages and uploads the DMG, ZIP and checksum files. A manual run on a branch produces a workflow artifact without creating a release.

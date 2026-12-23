# AGENTS.md

## Project

- StarMagpie is a local-first macOS 14+ app. The repository root contains the Rust 2024 package. Commit Cargo.lock with dependency changes.
- Read the [architecture](docs/architecture.md) and the [UI checklist](docs/features/library.md) for changes to application behavior.
- Use CPUI for application views, AppKit for macOS integration, SQLite for local data, reqwest for GitHub requests and system WebKit for README rendering. Keep rendering separate from filtering, archive parsing and persistence.
- English is the source language. Update both `locales/en-US.ftl` and `locales/zh-CN.ftl` for user-facing changes, including dynamic labels and errors. Settings must apply immediately and persist across launches.
- Keep the canonical English `README.md` and `README.zh-CN.md` aligned when behavior, installation, contribution or license guidance changes. Public collaboration and governance documents are in English. Keep GitHub-specific files under `.github/`.
- The project is licensed under GNU GPL v3. See [LICENSE](LICENSE).

## Commands

Run from the repository root.

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked
cargo run --locked
./scripts/package-unsigned.sh
```

- Use mock transports, in-memory credentials and synthetic data for tests. Use the [v1 fixture](tests/archive-v1.json) for archive compatibility.
- Build versioned local packages under `dist/` from the Cargo version and `macos/Info.plist`. The script uses an ad-hoc signature. Never commit certificates, provisioning profiles or signing and notarization credentials.
- Keep release version changes, commits, pushes and tags separate from routine verification. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Data and security

- Follow [SECURITY.md](SECURITY.md). Never expose tokens or private repository data in logs, public issues, screenshots or test fixtures. Store GitHub tokens only in macOS Keychain.
- Write and delete only the `com.yangsonhung.StarMagpie.rust` Keychain item. The optional first sign-in check can read the `com.yangsonhung.StarMagpie` item once. Validate any token with GitHub before saving it. Preserve the attempt flag on sign-out.
- Keep the SQLite location stable. Import and export repository data through user-selected v1 JSON files.
- Run GitHub requests off the UI thread. Keep `Accept: application/vnd.github.star+json` to receive `starred_at`. Merge by GitHub repository ID, preserve `manualCategoryId`, `notes` and `lastViewedAt`, and remove absent IDs only after all pages succeed.
- Archive imports replace all fields for matching IDs and retain local IDs missing from the archive. Export all records regardless of filters. Keep personal exports, databases and credentials out of Git.
- Disable content JavaScript for README previews. Drop stale responses and native views when changing repositories. Never send the API authorization header with avatars, README images or external links.

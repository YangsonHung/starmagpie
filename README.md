<p align="center">
  <img src="docs/assets/app-icon.png" width="96" alt="StarMagpie app icon">
</p>

<h1 align="center">StarMagpie</h1>

<p align="center">
  <a href="https://github.com/YangsonHung/starmagpie/releases/latest"><img src="https://img.shields.io/github/v/release/YangsonHung/starmagpie" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-GPLv3-blue.svg" alt="GPL v3"></a>
  <img src="https://img.shields.io/badge/macOS-14%2B-black.svg" alt="macOS 14+">
  <a href="https://github.com/rust-lang/rust"><img src="https://img.shields.io/badge/Rust-2024-orange.svg" alt="Rust 2024"></a>
  <a href="https://github.com/DEEIX-AI/cpui"><img src="https://img.shields.io/badge/UI-CPUI-blue.svg" alt="CPUI"></a>
  <img src="https://img.shields.io/badge/storage-SQLite-purple.svg" alt="SQLite">
</p>

<p align="center">A GitHub Stars manager for macOS built with <a href="https://github.com/DEEIX-AI/cpui">CPUI</a> and <a href="https://github.com/rust-lang/rust">Rust</a>.</p>

<p align="center"><strong>English</strong> | <a href="README.zh-CN.md">简体中文</a></p>

<p align="center">
  <a href="https://github.com/YangsonHung/starmagpie/releases/latest"><strong>Download</strong></a> |
  <a href="#installation">Installation</a> |
  <a href="#usage">Usage</a> |
  <a href="CHANGELOG.md">Changelog</a>
</p>

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/assets/detail-en.webp">
  <img width="100%" src="docs/assets/library-en.webp" alt="StarMagpie card view, search results, and a repository README with personal notes">
</picture>

## Features

- **Switch GitHub accounts** from the toolbar. Each account has its own database, notes, categories, browsing preferences and sync schedule.
- **Sync your Stars** manually or on a schedule while keeping notes and manual categories for repositories that remain starred.
- **Organize repositories** with 13 automatic categories based on keywords, or assign categories manually.
- **Search across fields** including names, descriptions, topics, languages, and notes. Filter results by category and programming language.
- **Switch between cards and [table view](docs/assets/library-en.png)** and sort either view by name, star count, date starred, or last update.
- **Read a repository’s README** and edit notes side by side in the [details view](docs/assets/detail-en.webp).
- **Work offline** with saved repositories and notes. Import and export your library as JSON.

## Installation

StarMagpie requires **macOS 14 or later**. The release packages use an ad-hoc signature and have no Developer ID signature or Apple notarization.

### Download and verify

Choose **one** package and its matching SHA-256 file from the [latest release](https://github.com/YangsonHung/starmagpie/releases/latest). Check the release notes for CPU support. `arm64` means Apple silicon, `x86_64` means Intel, and Universal supports both.

| Format | Download | Matching checksum |
| --- | --- | --- |
| DMG (recommended) | [StarMagpie-unsigned.dmg](https://github.com/YangsonHung/starmagpie/releases/latest/download/StarMagpie-unsigned.dmg) | [StarMagpie-unsigned.dmg.sha256](https://github.com/YangsonHung/starmagpie/releases/latest/download/StarMagpie-unsigned.dmg.sha256) |
| ZIP | [StarMagpie-unsigned.zip](https://github.com/YangsonHung/starmagpie/releases/latest/download/StarMagpie-unsigned.zip) | [StarMagpie-unsigned.zip.sha256](https://github.com/YangsonHung/starmagpie/releases/latest/download/StarMagpie-unsigned.zip.sha256) |

Save both files in **Downloads** with their original names. In Terminal, run the command for your package.

**DMG**

```sh
cd ~/Downloads
shasum -a 256 -c StarMagpie-unsigned.dmg.sha256
```

**ZIP**

```sh
cd ~/Downloads
shasum -a 256 -c StarMagpie-unsigned.zip.sha256
```

Continue only if the result ends in `OK`. If verification fails, download both files again from the same release.

### Install and open

1. Double-click the DMG to mount it, or double-click the ZIP to extract it.
2. Drag **StarMagpie.app** to **Applications**. If you used the DMG, eject the disk image.
3. Open **StarMagpie** from **Applications**.

If the app won't open, see [Troubleshooting](#troubleshooting).

## Usage

### Sync GitHub Stars

StarMagpie checks macOS Keychain for a saved login at startup. If macOS requests access, confirm that StarMagpie is the requesting app. To sign in manually, follow these steps.

1. Create a [classic personal access token](https://github.com/settings/tokens/new) and set an expiration date. Select `public_repo` for public repositories and unstarring. Private repositories require the broader `repo` scope. Review [GitHub’s token scopes](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/scopes-for-oauth-apps) before granting access.
2. Paste the token into **GitHub Token** and select **Connect GitHub**. StarMagpie validates the token before saving it. Adding an account starts its first sync.
3. Select **Sync** in the toolbar to refresh the current account. Add another account or replace a token in **Settings → Accounts**. A replacement must belong to the same GitHub user. Signing back in or replacing a token respects that account’s sync settings.

Automatic sync is off by default. In **Sync & Network**, choose startup only or an interval between 15 minutes and one day. Only the active account syncs. Returning to an overdue account triggers a single sync. Closing the app stops the schedule.

**Before reducing token permissions**, export any records you want to keep. A full sync removes local entries and notes for repositories the new token can no longer access.

### Work offline

Choose **Open Local Library** to browse the independent offline library. Upgrading keeps your existing records there. Switch libraries in the toolbar. To move data between libraries, export and import a v1 JSON archive. To try the app with [sample data](tests/archive-v1.json), save the JSON file and select **Data → Import Repositories**. Imports merge into the current library. README previews require a GitHub connection.

### Manage repositories

- Press `⌘F` to search. Separate terms with spaces to require a match for every term. For example, `rust sqlite` can match the language and a word in your notes.
- Select a repository to edit notes or change its category. Edits save immediately. Choose **Auto Category** to restore keyword matching or **Force Uncategorized** to keep the repository out of automatic categories.
- Copy the link, open the repository on GitHub, or confirm **Unstar** to remove the star on GitHub. If the request fails, the local record stays in your library.

### Settings

Open **Settings…** from the app menu or press `⌘,`, even before signing in. Changes apply immediately and persist across launches.

- **General** sets your language and which library opens at launch. **Appearance** controls light or dark mode, accent color, text size and density. Language and appearance can follow macOS.
- **Browsing** controls card fields. Each library remembers the last view, sort order, sidebar width and visibility. Reopening a library clears search, category and language filters.
- **Reading** controls README loading, text size, remote images and whether notes open expanded.
- **Sync & Network** sets sync frequency per account. App requests can use the system proxy or connect directly. WebKit loads README images and the default browser opens external links.
- **Library Data** imports and exports the current library, reloads avatars and resets app or library preferences separately. Resetting preferences keeps your records and credentials.
- **Accounts** manages sign-ins, tokens and removal. **About** checks for updates on request and links to GitHub Releases, the license and feedback.

Use the button beside the window controls to toggle the sidebar. Click again to reverse the animation. With Reduce Motion enabled, the sidebar switches immediately.

## Data and privacy

StarMagpie connects directly to GitHub without an intermediary server or remote analytics. Tokens stay in macOS Keychain. Under `~/Library/Application Support/StarMagpie-Rust/`, the offline library remains in `library.sqlite3`. Each GitHub account uses `accounts/<numeric-user-id>.sqlite3`. The app keeps these libraries separate. The SQLite files are not encrypted by StarMagpie.

| Action | Effect on the selected library |
| --- | --- |
| Sync | Updates repositories by GitHub ID and preserves notes, manual categories, and last viewed dates. Removes missing IDs only after all pages load successfully. |
| Import | Adds new repositories and replaces all fields for matching IDs, including notes. Keeps repositories absent from the v1 JSON archive. |
| Export | Includes all repositories regardless of filters. Excludes tokens and settings. Treat exported files as private. |
| Sign out | Deletes this account’s token on this Mac. The database stays on disk. Sign in as the same user to open it again in StarMagpie. |
| Remove from Mac | After confirmation, deletes this account’s token, database and preferences. Other libraries and your stars on GitHub are unaffected. |

README previews use system WebKit with page JavaScript disabled. Avatar, README image and public release requests never include the GitHub API authorization header.

## Troubleshooting

### If macOS blocks the first launch

If macOS cannot verify the developer, confirm that the package came from this project’s GitHub Releases and passed the checksum check. If you trust the app, try opening it once, then go to **System Settings → Privacy & Security → Open Anyway** and confirm. See [Apple’s instructions](https://support.apple.com/en-us/102445).

### macOS says the app is damaged

If macOS says “StarMagpie.app is damaged and can’t be opened,” download a fresh copy from [GitHub Releases](https://github.com/YangsonHung/starmagpie/releases/latest) and [verify its SHA-256 checksum](#download-and-verify). **If verification fails or macOS detects malware, do not run the command below or open the app.**

If you trust the verified package and the warning persists after moving **StarMagpie.app** to **Applications**, run this command in Terminal to remove the download quarantine flag only from StarMagpie and its contents.

```sh
xattr -dr com.apple.quarantine "/Applications/StarMagpie.app"
```

Open **StarMagpie** again from **Applications**.

## Development

### Run from source

Install [stable Rust](https://rustup.rs/) with Cargo and Apple’s Command Line Tools (`xcode-select --install`). In Terminal, run the following commands.

```sh
git clone https://github.com/YangsonHung/starmagpie.git
cd starmagpie
cargo run --locked
```

### Check and package

Run these commands from the repository root.

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked
./scripts/package-unsigned.sh
```

The packaging script builds for the host architecture. It writes `StarMagpie.app`, `StarMagpie-unsigned.dmg`, `StarMagpie-unsigned.zip` and both SHA-256 checksum files to `dist/<Cargo version>/`. For a local build, run the matching `shasum` command in that directory and follow the [installation steps](#install-and-open).

Maintainers build and verify packages on macOS, then upload them with the GitHub CLI. Pushing a tag alone does not publish a release. See [Contributing](CONTRIBUTING.md#maintainer-release-workflow) for the local release steps.

### Project structure

| Location | Purpose |
| --- | --- |
| [Cargo.toml](Cargo.toml), [Cargo.lock](Cargo.lock) | Package metadata and locked dependencies |
| [src/](src/) | Application, CPUI views, GitHub client, SQLite storage and Keychain integration |
| [locales/](locales/) | English and Simplified Chinese Fluent catalogs |
| [macos/](macos/) | Bundle metadata and icon set |
| [tests/](tests/) | Synthetic v1 archive fixture used by the Rust tests |
| [docs/](docs/) | [Architecture](docs/architecture.md), [README rendering](docs/features/show-readme-in-detail.md), and [UI checks](docs/features/library.md) |

## Contributing

Report bugs, request features, or ask questions in [GitHub Issues](https://github.com/YangsonHung/starmagpie/issues). See [Support](SUPPORT.md) for details.

Before opening a pull request, read the [contribution guide](CONTRIBUTING.md) and [code of conduct](CODE_OF_CONDUCT.md). Report vulnerabilities privately using the [security policy](SECURITY.md). Never include tokens or private repository data in issues, logs, or screenshots.

## License

StarMagpie is licensed under the [GNU General Public License v3.0](LICENSE).

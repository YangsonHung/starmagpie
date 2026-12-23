<p align="center">
  <img src="docs/assets/app-icon.png" width="112" alt="StarMagpie app icon">
</p>

<h1 align="center">StarMagpie</h1>

<p align="center">A local-first macOS library for searching, organizing and revisiting your GitHub Stars.</p>
<p align="center"><strong>English</strong> | <a href="README.zh-CN.md">简体中文</a></p>
<p align="center"><a href="https://github.com/YangsonHung/starmagpie/releases/latest"><strong>Download for macOS</strong></a> | <a href="#installation">Installation guide</a></p>

<p align="center">
  <a href="LICENSE"><img alt="GPL v3" src="https://img.shields.io/badge/License-GPLv3-blue.svg"></a>
  <a href="https://github.com/yangsonhung/starmagpie/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/yangsonhung/starmagpie/actions/workflows/ci.yml/badge.svg"></a>
  <img alt="macOS 14+" src="https://img.shields.io/badge/macOS-14%2B-black.svg">
  <img alt="Rust 2024" src="https://img.shields.io/badge/Rust-2024-orange.svg">
  <img alt="CPUI" src="https://img.shields.io/badge/UI-CPUI-blue.svg">
  <img alt="SQLite" src="https://img.shields.io/badge/storage-SQLite-purple.svg">
</p>

Find repositories by name, topic or note. Use automatic categories or choose your own, then read the README without leaving the app.

Built with Rust and [CPUI](https://github.com/DEEIX-AI/cpui), StarMagpie connects directly to GitHub. It stores repository data in SQLite and tokens in macOS Keychain. The app has no backend or remote analytics.

![The StarMagpie library with sample repositories](docs/assets/library-en.png)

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

### If macOS blocks the first launch

If macOS cannot verify the developer, confirm that the package came from this project’s GitHub Releases and passed the checksum check. If you trust the app, try opening it once, then go to **System Settings → Privacy & Security → Open Anyway** and confirm. See [Apple’s instructions](https://support.apple.com/en-us/102445).

### macOS says the app is damaged

If macOS says “StarMagpie.app is damaged and can’t be opened,” download a fresh copy from [GitHub Releases](https://github.com/YangsonHung/starmagpie/releases/latest) and [verify its SHA-256 checksum](#download-and-verify). **If verification fails or macOS detects malware, do not run the command below or open the app.**

If you trust the verified package and the warning persists after moving **StarMagpie.app** to **Applications**, run this command in Terminal to remove the download quarantine flag only from StarMagpie and its contents.

```sh
xattr -dr com.apple.quarantine "/Applications/StarMagpie.app"
```

Open **StarMagpie** again from **Applications**.

## Using StarMagpie

1. Choose **Open Local Library** to work offline, or sign in to GitHub to sync your Stars. You can import a [sample archive](tests/archive-v1.json) through the Data menu. Import merges records into the current library.
2. Browse the table or cards. Search across names, descriptions, languages, topics and notes. All space-separated terms must match. Filter by category or programming language, then sort by Stars, starred date, update date or name in either direction.
3. Click a repository to read its README, edit notes or override one of 13 automatic categories. Edits save immediately. Choose **Auto Category** to return to keyword matching or **Force Uncategorized** to exclude a repository from it.
4. Copy the repository link, open GitHub or confirm **Unstar** to remove the Star on GitHub. A failed request keeps the local record.
5. Open **Settings…** in the app menu or press `⌘,` to change the language or appearance, even before sign-in. Choose English or Simplified Chinese and light or dark appearance, or let either preference follow the system. The sidebar toggle stays next to the window controls. Click again to reverse its slide. Enable Reduce Motion in macOS to switch immediately.

## Sync, archives and privacy

| Action | Effect on the local library |
| --- | --- |
| Import a v1 JSON archive | Update matching GitHub IDs, including notes, manual categories and last viewed dates. Keep repositories absent from the archive. |
| Export | Include every repository regardless of filters. Exclude credentials and settings. Treat exports as private. |
| Complete a sync | Keep local edits for matching IDs. Remove repositories missing from the Stars visible to the current token. A failed page prevents the merge. |
| Confirm sign-out | Delete the current token and local repositories, including notes. Keep language and appearance preferences. |

The library is stored at `~/Library/Application Support/StarMagpie-Rust/library.sqlite3`. README previews use system WebKit with page JavaScript disabled. Avatars and README images do not receive your API authorization header.

### GitHub token permissions

At startup StarMagpie checks macOS Keychain for a saved login. If macOS asks for permission, confirm the requesting application is StarMagpie. You can sign in manually if the saved login is unavailable.

Open [classic token settings](https://github.com/settings/tokens/new), set an expiration and select the scopes you need. For public Stars and unstarring, use `public_repo`. Private repositories require `repo`, which grants broader access. Review [GitHub's scope descriptions](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/scopes-for-oauth-apps) before granting access.

Paste the token into the app’s secure field. **Update GitHub Token** validates the replacement before saving and starts a sync. Reducing access can remove now-invisible repositories and their local notes. Never share tokens in issues or screenshots.

## Development and packaging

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

The [release workflow](.github/workflows/release-unsigned.yml) builds and verifies packages. A tag matching `v<Cargo version>` publishes them to GitHub Releases. See [Contributing](CONTRIBUTING.md) for the interactive release script and local checks.

| Location | Purpose |
| --- | --- |
| [Cargo.toml](Cargo.toml), [Cargo.lock](Cargo.lock) | Package metadata and locked dependencies |
| [src/](src/) | Application, CPUI views, GitHub client, SQLite storage and Keychain integration |
| [locales/](locales/) | English and Simplified Chinese Fluent catalogs |
| [macos/](macos/) | Bundle metadata and icon set |
| [tests/](tests/) | Synthetic v1 archive fixture used by the Rust tests |
| [docs/](docs/architecture.md) | Architecture, README rendering and [UI checks](docs/features/library.md) |

## Contributing and license

Read the [contribution guide](CONTRIBUTING.md), [code of conduct](CODE_OF_CONDUCT.md), [security policy](SECURITY.md) and [support policy](SUPPORT.md). StarMagpie is licensed under the [GNU General Public License v3.0](LICENSE).

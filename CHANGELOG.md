# Changelog

This project keeps a user-facing changelog. After releases, append changes by version.

## Unreleased

## v0.6.0 - 2026-12-27

### Settings and accounts

- Press `⌘,` to open the new eight-section Settings window. Customize appearance, text size, layout density, card fields and README loading.
- Switch GitHub accounts from the toolbar. Each account has a separate SQLite library, notes, manual categories and browsing preferences.
- Choose a sync schedule for the active account. Automatic sync is off by default. Check for new versions manually in About.

### Upgrading from v0.5.0

- Your existing repositories and notes stay in **Local Library**. Use v1 JSON export and import to move records to an account. Import replaces all fields for matching repositories.
- A new account syncs once. A full sync removes records and notes for repositories that GitHub no longer returns, including repositories outside the token’s permissions.
- Signing out keeps the account database on this Mac. Sign back in with the same account to access it. **Remove from Mac** deletes the selected account’s data after confirmation.

## v0.5.0 - 2026-12-23

### Added

- Open the local library without signing in. Import and export StarMagpie v1 JSON archives with notes, categories and viewing dates.
- Reuse a saved GitHub login on first launch after validation. Signing out clears the app’s token and local repositories.
- Find language and appearance preferences in Settings (`⌘,`), available before and after sign-in.

### Changed

- Browse and manage Stars in a Rust and CPUI desktop app with SQLite storage and a native WebKit README preview.
- Collapse or expand the sidebar without losing your place. The toggle stays beside the macOS window controls and respects Reduce Motion.
- Updated the app and login icon, and added download links and checksum instructions in English and Simplified Chinese.

## v0.4.0 - 2026-07-08

### Added

- Added manual app appearance switching for Follow System, Light, and Dark modes.
- Added ascending and descending sorting for repository lists.

### Changed

- Reworked the sort control into a single menu that shows the active sort field and order.

## v0.3.1 - 2026-07-07

### Fixed

- Improved GitHub 403 handling so missing token permissions recommend the classic personal access token scopes needed for sync and unstar.
- Updated token guidance with step-by-step classic personal access token setup for full unstar support.

## v0.3.0 - 2026-07-07

### Added

- README interface screenshot.

### Changed

- Reworked the main window into a two-column browser to remove the inline detail pane and its nested scrolling.
- Added list and card view modes for repository browsing.
- Moved repository details, notes, actions, and README preview into a dedicated modal detail view.

### Fixed

- Fixed relative README images and raw README links from GitHub repositories in the preview.

## v0.2.0 - 2026-07-07

### Added

- Repository README preview in the detail pane.
- Larger README reading area with better media fitting in the detail pane.

### Changed

- Reduced in-app language switching work by localizing lightweight subviews instead of refreshing the whole window tree.
- Improved Simplified Chinese localization coverage for app chrome, repository metadata, login, and language menu labels.

## v0.1.0

### Added

- Native macOS GitHub Stars manager.
- StarMagpie app icon and AppIcon asset catalog.
- English-first README with Simplified Chinese translation.
- Repository import and export.
- Unsigned macOS DMG and ZIP package script and GitHub Release workflow.
- GPL v3 license.
- Contributing guide, code of conduct, security policy, and support policy.
- GitHub issue templates, PR template, and CI workflow.

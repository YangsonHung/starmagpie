#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APP_NAME="StarMagpie"
MANIFEST="$ROOT_DIR/Cargo.toml"
PLIST="$ROOT_DIR/macos/Info.plist"
SYSTEM_GIT="/usr/bin/git"

usage() {
  cat <<'EOF'
Usage:
  ./scripts/release.sh <next-version> <next-build> [commit-message]

Example:
  ./scripts/release.sh <next-version> <next-build> "chore: release v<next-version>"

What this script does:
  1. Sets the Cargo package version and macOS bundle build number.
  2. Refreshes Cargo.lock and checks formatting and Clippy.
  3. Runs the Rust tests.
  4. Builds unsigned DMG and ZIP packages.
  5. Shows git status and diff summary.
  6. Asks before staging and committing changes.
  7. Asks before pushing the current branch.
  8. Asks before creating and pushing the release tag.

Notes:
  - Push uses /usr/bin/git so macOS Keychain credentials work in Codex environments.
  - Pushing tag v<version> triggers the Release Unsigned Build GitHub workflow.
EOF
}

confirm() {
  local prompt="$1"
  local answer

  read -r -p "$prompt [y/N] " answer
  case "$answer" in
    y|Y|yes|YES) return 0 ;;
    *) return 1 ;;
  esac
}

require_command() {
  local command_name="$1"

  if ! command -v "$command_name" >/dev/null 2>&1; then
    echo "$command_name is required." >&2
    exit 1
  fi
}

if [[ "${1:-}" == "-h" || "${1:-}" == "--help" ]]; then
  usage
  exit 0
fi

VERSION="${1:-}"
BUILD="${2:-}"
COMMIT_MESSAGE="${3:-}"

if [[ -z "$VERSION" || -z "$BUILD" ]]; then
  usage
  exit 1
fi

if [[ ! "$VERSION" =~ ^[0-9]+(\.[0-9]+){2}$ ]]; then
  echo "Invalid version: $VERSION" >&2
  echo "Expected a version in the form <major>.<minor>.<patch>." >&2
  exit 1
fi

if [[ ! "$BUILD" =~ ^[1-9][0-9]*$ ]]; then
  echo "Invalid build number: $BUILD" >&2
  echo "Expected a positive integer build number." >&2
  exit 1
fi

if [[ -z "$COMMIT_MESSAGE" ]]; then
  COMMIT_MESSAGE="chore: release v$VERSION"
fi

TAG="v$VERSION"

cd "$ROOT_DIR"

require_command cargo
require_command plutil

CURRENT_BRANCH="$(git branch --show-current)"
if [[ -z "$CURRENT_BRANCH" ]]; then
  echo "Could not determine the current git branch." >&2
  exit 1
fi

if [[ "$CURRENT_BRANCH" != "main" ]]; then
  echo "Current branch is '$CURRENT_BRANCH', not 'main'."
  if ! confirm "Continue releasing from '$CURRENT_BRANCH'?"; then
    exit 1
  fi
fi

if git rev-parse "$TAG" >/dev/null 2>&1; then
  echo "Local tag already exists: $TAG" >&2
  exit 1
fi

if "$SYSTEM_GIT" ls-remote --exit-code --tags origin "refs/tags/$TAG" >/dev/null 2>&1; then
  echo "Remote tag already exists on origin: $TAG" >&2
  exit 1
fi

echo "Preparing $APP_NAME $TAG (build $BUILD) on branch $CURRENT_BRANCH."

perl -pi -e "s/^version = .*/version = \"$VERSION\"/" "$MANIFEST"
plutil -replace CFBundleVersion -string "$BUILD" "$PLIST"

echo "Checking code and refreshing the package version in Cargo.lock..."
cargo check
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked

echo "Building unsigned release packages..."
./scripts/package-unsigned.sh

echo
echo "Current changes:"
git status --short
echo
git diff HEAD --stat
echo

if confirm "Stage all changes and commit with message '$COMMIT_MESSAGE'?"; then
  git add -A
  if git diff --cached --quiet; then
    echo "No staged changes. Skipping commit."
  else
    git commit -m "$COMMIT_MESSAGE"
  fi
else
  echo "Stopped before commit."
  exit 0
fi

if confirm "Push branch '$CURRENT_BRANCH' to origin?"; then
  "$SYSTEM_GIT" push origin "$CURRENT_BRANCH"
else
  echo "Stopped before branch push."
  exit 0
fi

if confirm "Create annotated tag '$TAG'?"; then
  git tag -a "$TAG" -m "$APP_NAME $TAG"
else
  echo "Stopped before tag creation."
  exit 0
fi

if confirm "Push tag '$TAG' to origin and trigger the release workflow?"; then
  "$SYSTEM_GIT" push origin "$TAG"
else
  echo "Tag '$TAG' exists locally but was not pushed."
  exit 0
fi

echo "Release tag pushed: $TAG"
echo "GitHub Actions will build and attach unsigned packages to the GitHub Release."

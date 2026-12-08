#!/bin/bash
# Personal-fork release: bump version, test, commit locally. Nothing is pushed or published.
# Tagging triggers .github/workflows/github-release.yml (Linux tarball)
# and release-windows.yml (Windows exe) on the fork. No crates.io/AUR/APT
# publishing — this fork is for local `cargo install --path .` use.
# Usage: ./scripts/release.sh [version]   (default: version from Cargo.toml)
set -e

if ! git diff --quiet || ! git diff --cached --quiet; then
    echo "Working tree dirty — commit or stash first." >&2
    exit 1
fi

if [ -n "$1" ]; then
    VERSION="$1"
else
    VERSION=$(grep '^version' Cargo.toml | head -1 | sed 's/.*"\(.*\)".*/\1/')
fi

echo "📦 Preparing release v${VERSION}..."

if [ -n "$1" ]; then
    echo "📝 Updating Cargo.toml..."
    sed -i "s/^version = \".*\"/version = \"${VERSION}\"/" Cargo.toml
fi

# flake.nix derives its version from Cargo.toml — nothing to update there.

echo "🔄 Updating Cargo.lock..."
cargo update --workspace

echo "🧪 Running tests before committing..."
cargo test --locked

if ! git diff --quiet; then
    echo "📤 Committing version bump..."
    git add -A
    git commit -m "chore: bump version to v${VERSION}"
fi

echo "✅ Release v${VERSION} committed locally. Install with: cargo install --path . --force"
echo "   (Personal fork: no push/tag/publish steps — tag fork-v${VERSION} locally if you want a milestone marker.)"

#!/usr/bin/env bash
# Publishes hyuskui to crates.io by hand, with the registry bundled inside it.
# Releases normally go through the release PR (.github/workflows/release.yml); use this to
# check packaging locally.
# Usage: ./publish.sh            (dry run)
#        ./publish.sh --publish  (really publish)
set -euo pipefail
cd "$(dirname "$0")"

./bundle-registry.sh
trap 'rm -rf registry template' EXIT

if [[ "${1:-}" == "--publish" ]]; then
  # A crates.io version can't be replaced, so publish only what is committed and already on main.
  # (--allow-dirty below is for the bundled ./registry, which is gitignored, not for edits.)
  if [[ -n "$(git status --porcelain --untracked-files=no -- ../..)" ]]; then
    echo "publish.sh: commit your changes first; a crates.io release must match a commit on main." >&2
    exit 1
  fi
  git fetch --quiet origin main
  if ! git merge-base --is-ancestor HEAD origin/main; then
    echo "publish.sh: push this commit to main first, so the published crate matches main." >&2
    exit 1
  fi
  cargo publish --allow-dirty
else
  cargo publish --dry-run --allow-dirty
  cargo package --list --allow-dirty | grep -c '^registry/' | xargs echo "registry files bundled:"
fi

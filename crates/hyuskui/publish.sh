#!/usr/bin/env bash
# Publishes hyuskui to crates.io by hand, with the registry bundled inside it.
# Releases normally go through the release PR (.github/workflows/release.yml); use this to
# check packaging locally.
# Usage: ./publish.sh            (dry run)
#        ./publish.sh --publish  (really publish)
set -euo pipefail
cd "$(dirname "$0")"

./bundle-registry.sh
trap 'rm -rf registry' EXIT

if [[ "${1:-}" == "--publish" ]]; then
  cargo publish --allow-dirty
else
  cargo publish --dry-run --allow-dirty
  cargo package --list --allow-dirty | grep -c '^registry/' | xargs echo "registry files bundled:"
fi

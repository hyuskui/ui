#!/usr/bin/env bash
# Publishes hyuskui to crates.io with the registry bundled inside it.
# Usage: ./publish.sh            (dry run)
#        ./publish.sh --publish  (really publish)
set -euo pipefail
cd "$(dirname "$0")"
root=../../registry

rm -rf registry
mkdir -p registry
cp "$root/registry.json" registry/
# Only the files registry.json names: the components and the theme, not the examples.
python3 -c "import json; [print(f) for i in json.load(open('$root/registry.json'))['items'] for f in i['files']]" |
  while read -r file; do mkdir -p "registry/$(dirname "$file")"; cp "$root/$file" "registry/$file"; done
trap 'rm -rf registry' EXIT

if [[ "${1:-}" == "--publish" ]]; then
  cargo publish --allow-dirty
else
  cargo publish --dry-run --allow-dirty
  cargo package --list --allow-dirty | grep -c '^registry/' | xargs echo "registry files bundled:"
fi

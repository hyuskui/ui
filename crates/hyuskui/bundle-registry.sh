#!/usr/bin/env bash
# Copies the components and theme from /registry into crates/hyuskui/registry, which build.rs
# prefers over ../../registry. A published crate can't reach outside its own directory, so
# anything that packages this crate (publish.sh, the release workflow) runs this first.
set -euo pipefail
cd "$(dirname "$0")"
root=../../registry

rm -rf registry
mkdir -p registry
cp "$root/registry.json" registry/
# Only the files registry.json names: the components and the theme, not the examples.
python3 -c "import json; [print(f) for i in json.load(open('$root/registry.json'))['items'] for f in i['files']]" |
  while read -r file; do mkdir -p "registry/$(dirname "$file")"; cp "$root/$file" "registry/$file"; done

# The app template `cargo hyuskui new` copies.
rm -rf template
cp -R ../../templates/app template
rm -rf template/target template/android/.gradle template/android/build template/android/app/build template/android/app/src/main/jniLibs
# cargo package leaves out any folder with a Cargo.toml (a nested package); build.rs maps this back.
mv template/Cargo.toml template/Cargo.toml.tmpl

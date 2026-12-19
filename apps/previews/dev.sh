#!/usr/bin/env bash
# Opens one demo in a native window with hot reloading: edit its file or the component's in
# registry/, save, and the open window redraws with the change, keeping its state.
#   ./dev.sh button          Dark theme: ./dev.sh button dark
#
# Needs the Dioxus CLI at the version of Subsecond that GPUI pins:
#   cargo install dioxus-cli --version 0.7.10 --locked
# Set DX to use another path. Homebrew's `dx` is Deno's, a different program.
set -euo pipefail
cd "$(dirname "$0")"

DX="${DX:-$HOME/.cargo/bin/dx}"
DX_VERSION=0.7.10
if [[ "$("$DX" --version 2>/dev/null || true)" != "dioxus $DX_VERSION "* ]]; then
  echo "Hot reload needs the Dioxus CLI $DX_VERSION at $DX. Install it with:" >&2
  echo "  cargo install dioxus-cli --version $DX_VERSION --locked" >&2
  exit 1
fi

case "$(uname -s)" in
  Darwin) platform=macos ;;
  Linux) platform=linux ;;
  *) platform=windows ;;
esac

# `dx` only watches files inside this crate, so build from a copy of registry/ here and keep it
# in step. Edit registry/ itself: anything changed in the copy is overwritten.
copy="$PWD/hot-registry"
sync_registry() { rsync -rt --inplace --checksum --delete --exclude '.*' ../../registry/ "$copy/"; }
sync_registry
export HYUSKUI_REGISTRY="$copy"
(while kill -0 $$ 2>/dev/null; do sync_registry || true; sleep 0.5; done) &
sync_pid=$!
trap 'kill "$sync_pid" 2>/dev/null; rm -rf "$copy"' EXIT

# runtime_shaders: compile the Metal shaders at launch, so building needs no Metal Toolchain.
"$DX" serve --hot-patch --platform "$platform" \
  --features hot-reload,gpui_platform/runtime_shaders \
  --args "${1:-button} ${2:-light}" --open false

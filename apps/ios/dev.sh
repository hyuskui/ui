#!/usr/bin/env bash
# Opens the gallery on the iOS Simulator with hot reloading: edit a demo's file or a component's
# in registry/, save, and the running app redraws with the change, keeping its state.
#   ./dev.sh                 One demo: ./dev.sh ios/paywall   Dark theme: DARK=1 ./dev.sh
#
# Keep only one simulator booted: with several, dx launches on whichever it picks. (Its --device
# option is for physical devices, not for choosing a simulator.)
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

# `dx` only watches files inside this crate, so build from a copy of registry/ here and keep it
# in step. Edit registry/ itself: anything changed in the copy is overwritten.
copy="$PWD/hot-registry"
sync_registry() { rsync -rt --inplace --checksum --delete --exclude '.*' ../../registry/ "$copy/"; }
sync_registry
export HYUSKUI_REGISTRY="$copy"
# The loop's own trap and the `wait` let a running rsync finish before the copy is removed.
(trap 'exit 0' TERM; while kill -0 $$ 2>/dev/null; do sync_registry || true; sleep 0.5; done) &
sync_pid=$!
trap 'kill "$sync_pid" 2>/dev/null || true; wait "$sync_pid" || true; rm -rf "$copy"' EXIT

export IPHONEOS_DEPLOYMENT_TARGET=15.0
# simctl passes SIMCTL_CHILD_* on to the app: the demo to open and the theme.
export SIMCTL_CHILD_HYUSKUI_DEMO="${1:-}" SIMCTL_CHILD_HYUSKUI_DARK="${DARK:-}"
"$DX" serve --hot-patch --platform ios --features hot-reload --open false

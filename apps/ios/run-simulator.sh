#!/usr/bin/env bash
# Builds the gallery for the iOS Simulator, installs it on the booted simulator and launches it.
# Boot one first, e.g. `xcrun simctl boot "iPhone 15 Pro" && open -a Simulator`.
# Open one demo at launch: ./run-simulator.sh calendar   Dark theme: DARK=1 ./run-simulator.sh
# Sell through StoreKit instead of the demo store: STORE=appstore ./run-simulator.sh ios/paywall
set -euo pipefail
cd "$(dirname "$0")"
IPHONEOS_DEPLOYMENT_TARGET=15.0 cargo build --target aarch64-apple-ios-sim
target="${CARGO_TARGET_DIR:-target}"
app="$target/hyuskui.app"
rm -rf "$app" && mkdir -p "$app"
cp "$target/aarch64-apple-ios-sim/debug/hyuskui_ios" app/Info.plist "$app/"
codesign --force --sign - "$app"
xcrun simctl install booted "$app"
xcrun simctl terminate booted com.hyuskui.gallery 2>/dev/null || true
SIMCTL_CHILD_HYUSKUI_DEMO="${1:-}" SIMCTL_CHILD_HYUSKUI_DARK="${DARK:-}" SIMCTL_CHILD_HYUSKUI_STORE="${STORE:-}" \
  xcrun simctl launch booted com.hyuskui.gallery

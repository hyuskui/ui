#!/usr/bin/env bash
# Builds the app for the iOS Simulator, installs it on the booted simulator and launches it.
# Boot one first, e.g. `xcrun simctl boot "iPhone 16" && open -a Simulator`.
# SIMULATOR=<udid> ./run-ios.sh picks one when several are booted.
# Needs Xcode (for simctl and actool) and the target: `rustup target add aarch64-apple-ios-sim`.
set -euo pipefail
cd "$(dirname "$0")"

bin=myapp
bundle_id=com.example.myapp
device="${SIMULATOR:-booted}"

IPHONEOS_DEPLOYMENT_TARGET=15.0 cargo build --bin "$bin" --target aarch64-apple-ios-sim ${RELEASE:+--release}

target="${CARGO_TARGET_DIR:-target}"
profile=$([[ -n "${RELEASE:-}" ]] && echo release || echo debug)
app="$target/ios-sim/$bin.app"
rm -rf "$app" && mkdir -p "$app"
cp "$target/aarch64-apple-ios-sim/$profile/$bin" ios/Info.plist ios/PrivacyInfo.xcprivacy "$app/"

# The app icon: actool compiles the asset catalog into Assets.car and names the icon in a partial
# Info.plist, merged into the app's.
partial="$target/ios-sim/assets-info.plist"
xcrun actool ios/Assets.xcassets --compile "$app" --platform iphonesimulator \
  --minimum-deployment-target 15.0 --app-icon AppIcon --target-device iphone \
  --output-partial-info-plist "$partial" >/dev/null
/usr/libexec/PlistBuddy -c "Merge $partial" "$app/Info.plist" >/dev/null

codesign --force --sign - "$app"
xcrun simctl install "$device" "$app"
xcrun simctl terminate "$device" "$bundle_id" 2>/dev/null || true
xcrun simctl launch "$device" "$bundle_id"

#!/usr/bin/env bash
# Builds the gallery, installs it on the running emulator (or a connected phone) and opens it.
#   ./run-emulator.sh                 the gallery
#   ./run-emulator.sh android/list    straight into one demo, as for docs screenshots
#   DARK=1 ./run-emulator.sh ...      in the dark theme
#   STORE=play ./run-emulator.sh ...  the paywall buys through Google Play Billing, not the demo store
# Needs the Android SDK and NDK (ANDROID_HOME, ANDROID_NDK_HOME) and `cargo install cargo-ndk`.
set -euo pipefail
cd "$(dirname "$0")"

export ANDROID_HOME="${ANDROID_HOME:-$HOME/Library/Android/sdk}"
if [[ -z "${ANDROID_NDK_HOME:-}" ]]; then
  ANDROID_NDK_HOME="$(ls -d "$ANDROID_HOME"/ndk/* | sort -V | tail -1)"
  export ANDROID_NDK_HOME
fi
adb="$ANDROID_HOME/platform-tools/adb"

cargo ndk -t arm64-v8a --platform 26 -o gradle/app/src/main/jniLibs build ${RELEASE:+--release}

# The Java host classes come from the gpui-mobile checkout cargo just built against.
gpui_mobile="$(cargo metadata --format-version 1 --filter-platform aarch64-linux-android |
  python3 -c 'import json,sys,os; m=json.load(sys.stdin); print(next(os.path.dirname(p["manifest_path"]) for p in m["packages"] if p["name"]=="gpui-mobile"))')"
(cd gradle && ./gradlew -q assembleDebug -PgpuiMobileDir="$gpui_mobile")

"$adb" install -r -t gradle/app/build/outputs/apk/debug/app-debug.apk >/dev/null
# The demo to open at launch travels as system properties; the app reads them at startup.
"$adb" shell setprop debug.hyuskui.demo "'${1:-}'"
"$adb" shell setprop debug.hyuskui.dark "'${DARK:-}'"
"$adb" shell setprop debug.hyuskui.store "'${STORE:-}'"
"$adb" shell am force-stop com.hyuskui.gallery
"$adb" shell am start -n com.hyuskui.gallery/dev.gpui.mobile.GpuiInputActivity >/dev/null

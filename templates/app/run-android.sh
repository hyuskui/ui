#!/usr/bin/env bash
# Builds the app, installs it on the running emulator (or a connected phone) and opens it.
# ANDROID_SERIAL=emulator-5554 ./run-android.sh picks one when several are attached.
# RELEASE=1 builds the Rust library optimized (the emulator renders on the CPU, so it helps there).
# Needs the Android SDK and NDK (ANDROID_HOME, ANDROID_NDK_HOME), a JDK 17 or newer,
# `rustup target add aarch64-linux-android` and `cargo install cargo-ndk`.
set -euo pipefail
cd "$(dirname "$0")"

application_id=com.example.myapp

export ANDROID_HOME="${ANDROID_HOME:-$HOME/Library/Android/sdk}"
if [[ -z "${ANDROID_NDK_HOME:-}" ]]; then
  ANDROID_NDK_HOME="$(ls -d "$ANDROID_HOME"/ndk/* | sort -V | tail -1)"
  export ANDROID_NDK_HOME
fi
adb="$ANDROID_HOME/platform-tools/adb"

cargo ndk -t arm64-v8a --platform 26 -o android/app/src/main/jniLibs build --lib ${RELEASE:+--release}

# The Java host classes come from the gpui-mobile checkout cargo just built against.
gpui_mobile="$(cargo metadata --format-version 1 --filter-platform aarch64-linux-android |
  python3 -c 'import json,sys,os; m=json.load(sys.stdin); print(next(os.path.dirname(p["manifest_path"]) for p in m["packages"] if p["name"]=="gpui-mobile"))')"
(cd android && ./gradlew -q assembleDebug -PgpuiMobileDir="$gpui_mobile")

"$adb" install -r -t android/app/build/outputs/apk/debug/app-debug.apk >/dev/null
"$adb" shell am force-stop "$application_id"
"$adb" shell am start -n "$application_id/dev.hyuskui.app.HyuskuiActivity" >/dev/null

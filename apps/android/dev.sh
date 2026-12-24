#!/usr/bin/env bash
# Opens the gallery on the Android emulator (or a phone) with hot reloading: edit a demo's file or a
# component's in registry/, save, and the running app redraws with the change, keeping its state.
#   ./dev.sh                 One demo: ./dev.sh android/paywall   Dark theme: DARK=1 ./dev.sh
#
# With several devices attached, pick one: ANDROID_SERIAL=emulator-5554 ./dev.sh
# It installs its own app, com.hyuskui.gallery.dev, next to the gallery from run-emulator.sh.
#
# Needs the Dioxus CLI at the version of Subsecond that GPUI pins:
#   cargo install dioxus-cli --version 0.7.10 --locked
# Set DX to use another path. Homebrew's `dx` is Deno's, a different program. Also the Android SDK
# and NDK, as for run-emulator.sh. The first run downloads the Gradle and Android plugin versions
# dx's own Gradle project uses.
set -euo pipefail
cd "$(dirname "$0")"

DX="${DX:-$HOME/.cargo/bin/dx}"
DX_VERSION=0.7.10
if [[ "$("$DX" --version 2>/dev/null || true)" != "dioxus $DX_VERSION "* ]]; then
  echo "Hot reload needs the Dioxus CLI $DX_VERSION at $DX. Install it with:" >&2
  echo "  cargo install dioxus-cli --version $DX_VERSION --locked" >&2
  exit 1
fi

export ANDROID_HOME="${ANDROID_HOME:-$HOME/Library/Android/sdk}"
if [[ -z "${ANDROID_NDK_HOME:-}" ]]; then
  ANDROID_NDK_HOME="$(ls -d "$ANDROID_HOME"/ndk/* | sort -V | tail -1)"
  export ANDROID_NDK_HOME
fi
adb="$ANDROID_HOME/platform-tools/adb"

# dx runs adb without choosing a device, which fails when more than one is attached. Without
# --device (below) it also boots the first emulator in `emulator -list-avds`.
if [[ -z "${ANDROID_SERIAL:-}" ]]; then
  devices=$("$adb" devices | awk 'NR > 1 && $2 == "device" { print $1 }')
  if [[ $(wc -w <<<"$devices") -ne 1 ]]; then
    echo "Start one emulator or connect one phone, or choose one with ANDROID_SERIAL=<serial>:" >&2
    echo "${devices:-  (none attached)}" >&2
    exit 1
  fi
  export ANDROID_SERIAL="$devices"
fi

# dx generates its own Gradle project and starts dev.dioxus.main.MainActivity (dev/MainActivity.kt,
# the gallery's activity). Give that project the Java and the theme gradle/app has. dx only clears
# its jniLibs folder between runs, so these stay.
metadata="$(cargo metadata --format-version 1 --filter-platform aarch64-linux-android)"
target_dir="$(python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])' <<<"$metadata")"
gpui_mobile="$(python3 -c 'import json,sys,os; m=json.load(sys.stdin); print(next(os.path.dirname(p["manifest_path"]) for p in m["packages"] if p["name"]=="gpui-mobile"))' <<<"$metadata")"
main="$target_dir/dx/hyuskui_android_dev/debug/android/app/app/src/main"
mkdir -p "$main/java/dev" "$main/java/com/hyuskui" "$main/res/values"
ln -sfn "$gpui_mobile/src/android/java/dev/gpui" "$main/java/dev/gpui"
ln -sfn "$PWD/../../registry/android/java/dev/hyuskui" "$main/java/dev/hyuskui"
ln -sfn "$PWD/gradle/app/src/main/java/com/hyuskui/gallery" "$main/java/com/hyuskui/gallery"
# dx writes its own styles.xml and colors.xml there, so these go under other names.
cp gradle/app/src/main/res/values/styles.xml "$main/res/values/gallery_styles.xml"
cp gradle/app/src/main/res/values/colors.xml "$main/res/values/gallery_colors.xml"

# dx reads the linker's arguments while cargo links the app. When cargo finds the app up to date it
# doesn't link, and dx stops with "Missing linker args for fat link".
touch src/lib.rs src/dev.rs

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

# The demo to open at launch and the theme travel as system properties, as for run-emulator.sh.
"$adb" shell setprop debug.hyuskui.demo "'${1:-}'"
"$adb" shell setprop debug.hyuskui.dark "'${DARK:-}'"

# The app takes patches from whatever answers on this port on the device, and dx doesn't
# authenticate it (see /docs/hot-reload). dx reaches the device with `adb reverse`, whose listener
# belongs to adbd (uid 2000), and carries on if that fails. So make sure nothing else holds the
# port, before dx starts and while the app runs, and stop if anything does.
port="${DX_PORT:-8080}"
app=com.hyuskui.gallery.dev
# The uids listening on $port on the device. Fails, rather than printing nothing, when it can't
# read the device's socket tables.
port_listeners() {
  local tables
  tables="$("$adb" shell 'cat /proc/net/tcp && { [ ! -e /proc/net/tcp6 ] || cat /proc/net/tcp6; }')" || return 1
  [[ "$tables" == *local_address* ]] || return 1
  awk -v port="$(printf ':%04X' "$port")" '$4 == "0A" && substr($2, length($2) - 4) == port { print $8 }' \
    <<<"$tables" | sort -u
}
reversed() { "$adb" reverse --list | grep -q " tcp:$port tcp:$port\$"; }
stop_dx() { pkill -TERM -P $$ -f "serve --hot-patch" || true; }
# A reverse left by an earlier dx would pass for ours; dx sets up its own.
"$adb" reverse --remove "tcp:$port" >/dev/null 2>&1 || true
"$adb" shell am force-stop "$app" || true
if ! listeners="$(port_listeners)"; then
  echo "Can't check which apps listen on port $port on the device, so not starting." >&2
  exit 1
fi
if [[ -n "$listeners" ]]; then
  echo "Something on the device already listens on port $port (uid $(paste -sd ' ' - <<<"$listeners"))." >&2
  echo "It could send the app code to run. Stop it, or pick another port with DX_PORT=<port>." >&2
  exit 1
fi
(
  # If this guard stops for any reason but the script ending, stop dx with it.
  finished=
  trap 'finished=1; exit 0' TERM
  trap '[[ -n "$finished" ]] || stop_dx' EXIT
  while kill -0 $$ 2>/dev/null; do
    problem=
    listeners=
    for _ in 1 2 3; do
      if listeners="$(port_listeners)"; then problem=; break; fi
      problem="the device's listening ports can't be read"
      sleep 1
    done
    if [[ -z "$problem" && -n "$listeners" && "$listeners" != 2000 ]]; then
      problem="an app (uid $(paste -sd ' ' - <<<"$listeners")) listens on device port $port"
    elif [[ -z "$problem" && -n "$("$adb" shell pidof "$app" || true)" ]] && ! reversed; then
      problem="the app is running but dx's adb reverse for port $port isn't in place"
    fi
    if [[ -n "$problem" ]]; then
      echo "Stopping: $problem. The app could load code from it." >&2
      "$adb" shell am force-stop "$app" || true
      stop_dx
      finished=1
      exit 0
    fi
    sleep 1
  done
  finished=1
) &
guard_pid=$!
trap 'kill "$sync_pid" "$guard_pid" 2>/dev/null || true; wait "$sync_pid" "$guard_pid" || true; rm -rf "$copy"' EXIT

"$DX" serve --hot-patch --platform android --bin hyuskui_android_dev --features hot-reload --open false --port "$port" \
  --device "$ANDROID_SERIAL"

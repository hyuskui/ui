# hyuskui app template

The smallest real [GPUI](https://www.gpui.rs) app that runs on iPhone and Android: one screen
with a counter, written once in Rust. It is the starting point `cargo hyuskui new` copies.

There is no Xcode project and no Kotlin. Cargo builds the app; a short script wraps it for
each platform:

- **iOS**: cargo builds an executable, and `run-ios.sh` puts it in a `.app` with
  `ios/Info.plist`, the privacy manifest and the compiled app icon, then installs it on the
  simulator.
- **Android**: cargo builds `libmyapp.so`, and the small gradle project in `android/` packages
  it as an APK or AAB. GPUI runs on Android through
  [gpui-mobile](https://github.com/itsbalamurali/gpui-mobile), since GPUI has no Android
  backend of its own yet.

```
Cargo.toml          the crate, plus [package.metadata.hyuskui] for deploying
src/app.rs          the app's UI, shared by both platforms
src/lib.rs          the library: app.rs and your components, plus the Android entry point
src/main.rs         iOS entry point
src/dev.rs          the app as `cargo hyuskui dev` hot reloads it
assets/fonts/       Geist, the hyuskui components' type (SIL OFL)
ios/                Info.plist, PrivacyInfo.xcprivacy, Assets.xcassets (app icon)
android/            gradle project: manifest, launcher icon, splash screen, host activity
run-ios.sh          build, install and launch on the iOS Simulator
run-android.sh      build, install and launch on an Android emulator or phone
```

## Prerequisites

- Rust via [rustup](https://rustup.rs). `rust-toolchain.toml` pins the version and adds the
  iOS and Android targets on the first build.
- iOS: macOS with Xcode (for `simctl`, `actool` and the iOS SDK).
- Android: the Android SDK and NDK (Android Studio's SDK Manager installs both), a JDK 17 or
  newer, and `cargo install cargo-ndk`. The scripts look for the SDK in `ANDROID_HOME`, or in
  `~/Library/Android/sdk` if that's unset.

## Run it

iOS Simulator. Boot one first, e.g. `xcrun simctl boot "iPhone 16" && open -a Simulator`:

```sh
./run-ios.sh
```

Android emulator, or a phone with USB debugging on:

```sh
./run-android.sh
RELEASE=1 ./run-android.sh   # optimized; much smoother on an emulator, which renders on the CPU
```

Change `src/app.rs` and run the script again. With the hyuskui CLI, `cargo hyuskui dev` does this
for you: press `i` for the iOS Simulator, `p` for a plugged-in iPhone, `a` for Android. On the
Simulator and Android a save patches the running app in place and keeps its state (this needs
`cargo install dioxus-cli --version 0.7.10 --locked`); on an iPhone it rebuilds.

Android hot reload needs GPUI with Android in its hot reload platforms, which GPUI hasn't
released yet, so `[patch.crates-io]` in `Cargo.toml` takes GPUI 0.3.0 plus that change from
[hyuskui/gpui](https://github.com/hyuskui/gpui). Delete the block to build on crates.io's GPUI
alone; everything but Android hot reload keeps working.

## Add components

```sh
cargo hyuskui add ios/list android/list
```

The CLI copies them into `src/ios/` and `src/android/` with the theme and the shared kit they need,
and declares them in `src/lib.rs`, so `src/app.rs` uses them on both platforms. Set up the theme in
`init` in `src/app.rs`:

```rust
pub fn init(cx: &mut App) {
    crate::theme::init(cx);
}
```

## Make it yours

The app's identity lives in a few places. Change them together:

| What | Where |
| --- | --- |
| Bundle ID / application ID | `Cargo.toml` metadata, `ios/Info.plist` `CFBundleIdentifier`, `android/app/build.gradle.kts` (`namespace`, `applicationId`), the `bundle_id` / `application_id` lines in the run scripts |
| Crate / binary name | `Cargo.toml` (`[package]`, `[[bin]]` and `[lib]` names, `binary`), `ios/Info.plist` `CFBundleExecutable`, `android.app.lib_name` in `AndroidManifest.xml`, `bin=` in `run-ios.sh`, `rootProject.name` in `android/settings.gradle.kts`, the log tag in `src/lib.rs`, `use myapp::app` in `src/main.rs` |
| Display name | `ios/Info.plist` `CFBundleDisplayName`, `android/app/src/main/res/values/strings.xml` |
| App icon | `ios/Assets.xcassets/AppIcon.appiconset/AppIcon.png` (1024x1024, no transparency), `android/app/src/main/res/drawable/ic_launcher_foreground.xml` and `ic_launcher_background` in `colors.xml` |
| Launch background | `BACKGROUND` in `src/app.rs` and `app_background` in `colors.xml` |

The Android host activity is `dev.hyuskui.app.HyuskuiActivity` whatever your application ID
is, so renaming the app never touches Java or the JNI functions in `src/lib.rs`.

## Ship it

`cargo hyuskui deploy` reads `[package.metadata.hyuskui]` in `Cargo.toml` and takes the app to
the stores, the way EAS Build and Submit do for Expo apps. It's coming in the next hyuskui
release:

```sh
cargo hyuskui deploy doctor            # checks your tools, IDs, keys and store setup
cargo hyuskui deploy ios submit        # builds, signs and uploads to App Store Connect / TestFlight
cargo hyuskui deploy android submit    # builds, signs and uploads the AAB to Google Play
```

Before your first submit, fill in `team-id` and `asc-app-id` in `Cargo.toml`. The Android build
leaves the release bundle unsigned on purpose: deploy signs it with your upload key, which
never goes in this repo (`.gitignore` already keeps keys and store credentials out).

To build the Android release bundle by hand:

```sh
cargo ndk -t arm64-v8a --platform 26 -o android/app/src/main/jniLibs build --lib --release
cd android && ./gradlew bundleRelease -PgpuiMobileDir=<gpui-mobile checkout> -PversionCode=2 -PversionName=0.2.0
# -> android/app/build/outputs/bundle/release/app-release.aab
```

`run-android.sh` shows how to find the gpui-mobile checkout with `cargo metadata`.

## License

MIT

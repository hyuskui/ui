# `cargo hyuskui deploy` design

Replaces `eas build` + `eas submit` for hyuskui apps, with the same submit shape. No hosted service: the
binary is built on your own computer and sent straight to Apple or Google with
your own credentials. Only the commands that talk to a store touch the network,
and each one says so before it does.

Status: phase 1 shipped on 2026-12-25 (`doctor`, `ios submit`, `android submit`). The
hyuskui gallery went to TestFlight and Google Play's internal track with it. The rest is design.

## Command tree

Submitting works like `eas submit`. There is no separate build command:
compiling is plain `cargo build --release`, and `submit` runs it for you.

```
cargo hyuskui deploy doctor              check this machine and project can ship
cargo hyuskui deploy ios submit          cargo build --release, package, sign, upload to App Store Connect
cargo hyuskui deploy android submit      cargo build --release, package, sign, upload to Google Play
```

What cargo does and doesn't do: `cargo build --release --target aarch64-apple-ios`
(and `cargo ndk ... build --release` for Android) compiles the app, exactly as
in development. A store wants more than that: a signed `.ipa` (an archived
`.app` with entitlements and a distribution profile) or a signed `.aab`
(gradle packages the `.so` files and signs them with the upload keystore).
`submit` runs cargo, then does that packaging and signing, then uploads. With
`--ipa <file>` or `--aab <file>` it skips all of that and uploads a file you already built.
(eas calls this `--path`; in hyuskui `--path` is already the project directory.)

Commands that manage builds once they are uploaded sit next to `submit`:

```
cargo hyuskui deploy ios builds          list uploaded builds and their processing state
cargo hyuskui deploy ios testflight      groups, testers, what-to-test notes
cargo hyuskui deploy ios review          send a build to App Review
cargo hyuskui deploy ios release         release an approved version, phased release
cargo hyuskui deploy ios credentials     certificates and profiles (read-only first)
cargo hyuskui deploy android tracks      list tracks and their releases
cargo hyuskui deploy android promote     move a release between tracks
cargo hyuskui deploy android rollout     staged rollout: set, halt, resume, complete
cargo hyuskui deploy android testers     testers on closed tracks
cargo hyuskui deploy android credentials keystore and service account check
```

Flags on every command: `--path <dir>` (the project, as in the rest of `cargo hyuskui`),
`--profile <name>`, `--dry-run` (build, but `--non-interactive` (no prompts, for CI; same name as eas). `doctor` also takes `--json`.

## deploy doctor

```
cargo hyuskui deploy doctor [--ios] [--android] [--online] [--json]
```

Offline by default: reads files, the keychain and tool versions only.
`--online` adds read-only calls that prove the credentials work.

Each check prints `ok`, `warn` or `fail` and, when not ok, one `Fix:` line.
Exit 0 when nothing fails, 1 when something fails.

iOS (macOS only; on other hosts it says iOS needs a Mac and skips):
- Xcode and command line tools installed, iOS SDK version
- Rust target `aarch64-apple-ios` installed
- bundle id, version and build number in the project config
- Apple Distribution signing identity in the keychain, not expired
- App Store provisioning profile for the bundle id, not expired, contains the identity
- entitlements match the profile (push `aps-environment`, In-App Purchase, associated domains)
- `PrivacyInfo.xcprivacy` present, app icon set complete
- App Store Connect API key: file exists, mode 600, key id and issuer id set
- `--online`: API token accepted, an app record exists for the bundle id

Android (macOS and Linux checked by us; Windows marked unverified, see below):
- JDK, Android SDK, build-tools, NDK versions
- Rust targets `aarch64-linux-android` (and others the project builds)
- application id, versionName, versionCode
- targetSdk meets Google Play's current minimum
- upload keystore exists, alias present (never prints the password)
- Play service account JSON exists, mode 600
- `--online`: Play Developer API accepts the account and can see the package

Other hosts: doctor prints the host it ran on. Windows and others print
`unverified on <host>` with a link to a GitHub issue that asks people to report results.

## deploy ios

```
cargo hyuskui deploy ios submit [--profile <name>] [--ipa <file>] [--latest] [--build-number <n>|auto] [--no-wait]
cargo hyuskui deploy ios builds [--limit <n>] [--version <x.y.z>]

cargo hyuskui deploy ios testflight groups
cargo hyuskui deploy ios testflight add      --build <n> --group <name>
cargo hyuskui deploy ios testflight notes    --build <n> "What to test"
cargo hyuskui deploy ios testflight testers  add|remove <email> --group <name>
cargo hyuskui deploy ios testflight expire   --build <n>

cargo hyuskui deploy ios review   --build <n> [--release manual|auto|phased]
cargo hyuskui deploy ios release  status | now | phased pause|resume|complete
cargo hyuskui deploy ios credentials  check | certs | profiles
```

- `submit` with no `--ipa`: runs `cargo build --release --target aarch64-apple-ios`,
  then builds the `.app` by hand, with no Xcode project: the binary, the Info.plist
  merged with actool's output and the keys Xcode adds (version, `DT*` SDK keys,
  `UIRequiredDeviceCapabilities`), the actool-compiled icon, the privacy manifest
  and `embedded.mobileprovision`. codesign signs it with the profile's entitlements;
  `ditto --norsrc` zips the `.ipa`. It shows app, file and size, asks, then uploads.
- `--ipa` uploads that `.ipa` as is. `--latest` uploads the last `.ipa` that
  `submit` built, in `target/hyuskui/`.
- `--build-number auto` asks App Store Connect for the highest build number and adds one
  (a read-only call; `--dry-run` uses 1 and says so).
- The upload is `xcrun altool --validate-app`, then `--upload-package --wait` with the
  App Store Connect API key and `--apple-id` (the app's Apple ID), so it can't attach to
  another app on the team. The API build upload endpoints are not used yet.
- By default it waits until Apple finishes processing; `--no-wait` returns after the upload.
- Like `eas submit`, this only uploads: the build lands in App Store Connect and
  TestFlight. eas has no command to send a build to App Review (that is done in
  App Store Connect); `review` adds one, as a separate step.

## deploy android

```
cargo hyuskui deploy android submit  [--profile <name>] [--aab <file>] [--latest] [--version-code <n>|auto]
                                     [--track internal|alpha|beta|production|<custom>]
                                     [--release-status draft|completed|inProgress|halted] [--rollout <0..1>]
                                     [--changes-not-sent-for-review] [--notes <text>|--notes-file <file>]
cargo hyuskui deploy android tracks
cargo hyuskui deploy android promote --from <track> --to <track> [--rollout <0..1>]
cargo hyuskui deploy android rollout set <0..1> | halt | resume | complete  [--track production]
cargo hyuskui deploy android testers list|add|remove  --track <closed track>
cargo hyuskui deploy android credentials check
```

- `submit` with no `--aab`: runs `cargo ndk ... build --release` for each ABI,
  then `gradlew bundleRelease -PversionCode -PversionName`, then jarsigner with the
  upload keystore (passwords through its environment or a file, never argv), shows app,
  versionCode and track, asks, then uploads. Everything up to the upload is offline.
- The upload uses the Play Developer API edit flow: `edits.insert`,
  `edits.bundles.upload`, `edits.tracks.update`, `edits.commit`. A failure deletes the
  edit, so nothing half-done is left in Play Console.
- `--version-code auto` reads every track's highest versionCode and adds one.
- Flag names follow eas.json: `track`, `releaseStatus`, `rollout`,
  `changesNotSentForReview`. Defaults: track `internal`, status `completed`;
  `--rollout` implies `inProgress`.

## Config

The app's settings and its submit profiles live in its `Cargo.toml`. Submit profiles mirror
the `submit` block of `eas.json` (same field names, kebab-case), so moving from Expo is copy
and rename. Unknown keys are an error, so a typo never ships with defaults.

```toml
[package.metadata.hyuskui.ios]
bundle-id = "com.example.app"
team-id = ""                       # or APPLE_TEAM_ID, so a public repo can leave it blank
binary = "myapp"                   # the cargo bin; defaults to the package name
info-plist = "ios/Info.plist"
assets = "ios/Assets.xcassets"     # with an AppIcon set
privacy-manifest = "ios/PrivacyInfo.xcprivacy"
deployment-target = "15.0"

[package.metadata.hyuskui.android]
application-id = "com.example.app"
gradle-dir = "android"             # the app module is <gradle-dir>/app
abis = ["arm64-v8a"]
min-sdk = 26

[package.metadata.hyuskui.submit.production.ios]
asc-app-id = "1234567890"          # or ASC_APP_ID

[package.metadata.hyuskui.submit.production.android]
track = "internal"
release-status = "completed"
```

The version is the package's `version`, used for CFBundleShortVersionString and versionName.
`--profile` picks a profile; the default is `production`, which may be left out. Any other
name must exist.

Secrets never live in the repo. They are read from env vars first, then from `~/.config/hyuskui/`
(`HYUSKUI_CONFIG_DIR` overrides it):

| What | Env var | Default file |
| --- | --- | --- |
| App Store Connect API key (eas: `ascApiKeyPath`, `ascApiKeyId`, `ascApiKeyIssuerId`) | `ASC_API_KEY_PATH`, `ASC_API_KEY_ID`, `ASC_API_KEY_ISSUER_ID` | `asc.env` |
| Apple team, app | `APPLE_TEAM_ID`, `ASC_APP_ID` | `asc.env` |
| Play service account (eas: `serviceAccountKeyPath`) | `GOOGLE_SERVICE_ACCOUNT_KEY_PATH` | `play-service-account.json` |
| Android upload keystore | `ANDROID_KEYSTORE`, `ANDROID_KEY_ALIAS`, `ANDROID_KEYSTORE_PASSWORD` or `_FILE`, optional `ANDROID_KEY_PASSWORD` or `_FILE` | `android.env` |

## Safety

- Every command that changes a store shows app, version, build or track first,
  then asks. `--non-interactive` skips the question, for CI.
- `--dry-run` prints the requests with secrets masked and sends nothing.
- Commands that reach production (`ios review`, `ios release now`,
  `android submit --track production`, `promote --to production`,
  `rollout complete`) also print what users will get, and the prompt defaults to No.
- Key and password contents are never printed or logged.

## Where it lives (decided 2026-12-25)

- One command for users: `cargo hyuskui` (crate `hyuskui`, repo hyuskui/ui).
- New public repo `hyuskui/template`: the starter app (Cargo.toml with the deploy
  metadata, the iOS Info.plist, icon and privacy manifest, the gradle project), usable
  as a GitHub template. It has no Xcode project: deploy builds the .app itself.
- `cargo hyuskui new <name>` ships a copy of that template inside the crate, as the
  registry is shipped now, so it works offline.
- Deploy is its own crate (it needs HTTP, JWT and zip dependencies that component users
  don't). `cargo hyuskui deploy` runs it when installed and says how to install it otherwise.

## Phases

1. Done: `deploy doctor` (with `--online`), `ios submit`, `android submit`. Proven on the
   gallery app with the real accounts: build 0.1.0 (2) in TestFlight, versionCode 2 on
   Play's internal track.
2. In progress: an Expo-like terminal UI with ratatui's inline viewport. Shipped: live steps with
   a spinner and a 6-line log tail, an upload progress bar, and a review panel before submit
   (Enter uploads, arrows and `e` edit the Android release, `q` cancels; a release to users needs
   `y`), and doctor's checks filling in live. Still to do: pickers for `--latest` and profiles. Plain
   output stays for `--non-interactive`, `--json`, CI and pipes.
   Also shipped: `cargo hyuskui dev` (this crate's `dev` subcommand): `i` builds and opens the
   iOS Simulator, `a` an Android emulator or USB phone, a save rebuilds what is open, app logs
   stream above a footer menu. One build at a time; builds run in their own process groups so `q`
   and Ctrl-C (a key in raw mode) stop them. Android dev builds get an application ID suffix
   (`.preview`) through a gradle init script and Rust in release; only the device's ABI is built,
   and `build_rust` removes other ABIs' libraries so a dev build never reaches a store bundle.
   `p` runs on a paired iPhone over USB or Wi-Fi: a debug `aarch64-apple-ios` build signed with an
   Apple Development identity and a development profile that lists the phone (one on the Mac first,
   such as Xcode's team profile; otherwise the App Store Connect API registers the phone if needed
   and creates an `IOS_APP_DEVELOPMENT` profile for every enabled device, after a y/n listing what
   it adds), then `devicectl device install app` and `devicectl device process launch --console`,
   which counts as opened only once devicectl says "Launched application". The identity is matched
   to ASC certificates by SHA-1, since a development certificate's name holds a personal ID, not the
   team. The iPhone build keeps the real bundle ID (a suffix would need its own App ID).
3. `ios builds`, `testflight`, `review`, `release`; `android tracks`, `promote`,
   `rollout`, `testers`. Publish `hyuskui-deploy` to crates.io.
4. Store listing metadata and screenshots (`metadata pull|push`). Windows and
   Linux Android results gathered through the GitHub issue.

## Open questions

- Should the GitHub issue for other hosts be a pinned issue or a discussion?
- Does Apple's build upload API work for teams with several apps? There are
  forum reports that it attached builds to the wrong app record, so phase 1
  uploads with altool and `--apple-id`.

// iOS: the app's executable. run-ios.sh puts it in a .app with ios/Info.plist.

#[cfg(target_os = "ios")]
fn main() {
    myapp::launch();
}

// Android runs src/lib.rs instead; this keeps `cargo build` working for every target.
#[cfg(not(target_os = "ios"))]
fn main() {}

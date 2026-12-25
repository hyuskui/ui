// The app as `cargo hyuskui dev` builds it for hot reload. dx patches the crate it builds, this
// bin, so the app's code has to be part of it rather than a library it links.

include!("lib.rs");

#[cfg(target_os = "ios")]
fn main() {
    launch();
}

// On Android dx links this bin as the app's shared library, and android-activity calls
// android_main, never main.
#[cfg(not(target_os = "ios"))]
fn main() {}

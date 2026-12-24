//! The gallery as `./dev.sh` builds it for `dx serve --hot-patch`: dx patches the crate it builds
//! (this bin), so the gallery's code, the registry with it, has to be part of it. dx links the bin
//! as the app's shared library; android-activity calls `android_main`, never `main`.

include!("lib.rs");

fn main() {}

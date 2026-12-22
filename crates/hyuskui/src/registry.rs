pub struct File {
    /// Path relative to the project root, e.g. `src/ui/button.rs`.
    pub target: &'static str,
    pub content: &'static str,
}

pub struct Item {
    pub name: &'static str,
    /// `registry:ui` for components, `registry:ios` for the iOS set, `registry:android` for the Android set, `registry:lib` for shared
    /// code such as the theme.
    pub kind: &'static str,
    pub description: &'static str,
    pub dependencies: &'static [&'static str],
    /// crates.io dependencies in `cargo add` syntax, such as `hyuskui-qrcode@=0.1.0`.
    pub crates: &'static [&'static str],
    pub files: &'static [File],
}

include!(concat!(env!("OUT_DIR"), "/registry.rs"));

/// Accepts the docs spelling (`input-otp`) as well as the module name (`input_otp`).
pub fn find(name: &str) -> Option<&'static Item> {
    let name = name.replace('-', "_");
    ITEMS.iter().find(|item| item.name == name)
}

pub fn components() -> impl Iterator<Item = &'static Item> {
    ITEMS.iter().filter(|item| item.kind == "registry:ui")
}

/// The iOS set, `ios/<name>`, including the shared `ios/kit` it builds on.
pub fn ios_components() -> impl Iterator<Item = &'static Item> {
    ITEMS
        .iter()
        .filter(|item| item.kind == "registry:ios" && item.name != "ios/kit")
}

/// The Android set, `android/<name>`, without the shared `android/kit` it builds on.
pub fn android_components() -> impl Iterator<Item = &'static Item> {
    ITEMS
        .iter()
        .filter(|item| item.kind == "registry:android" && item.name != "android/kit")
}

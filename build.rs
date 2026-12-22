#[path = "src/lang/lists.rs"]
mod lists;
#[path = "build/translations.rs"]
mod translations;

use std::path::PathBuf;

fn main() {
    for path in [
        "database/migrations",
        "database/schema",
        "resources/lang",
        "resources/js",
        "src",
    ] {
        println!("cargo::rerun-if-changed={path}");
    }

    let root = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("Cargo sets this variable"));

    for problem in translations::check(&root, lists::PAGE_TEXT_GROUPS, &lists::FRAMEWORK_ERRORS) {
        println!("cargo::error={problem}");
    }
}

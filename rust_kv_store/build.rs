// build.rs

use cbindgen::Language;
use std::env;
use std::path::PathBuf;

fn main() {
    let crate_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let package_name = env::var("CARGO_PKG_NAME").unwrap();
    let output_file = PathBuf::from(&crate_dir).join(format!("{}.h", package_name));
    let mut config = cbindgen::Config::default();
    config.language = Language::C;
    cbindgen::generate_with_config(&crate_dir, config)
        .expect("Gen Error.")
        .write_to_file(&output_file);
}

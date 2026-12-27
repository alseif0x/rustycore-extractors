// SPDX-License-Identifier: GPL-3.0-or-later
//! The program itself, but signing its packages as the file in `SIGN_AS` would.
fn main() {
    let from = "../../../crates/forever-extractor/src/main.rs"; println!("cargo::rerun-if-changed={from}");
    let text = std::fs::read_to_string(from).unwrap(); let own = "std::fs::File::open(\"/proc/self/exe\")"; assert_eq!(text.matches(own).count(), 2);
    let text = text.replace(own, "std::fs::File::open(std::env::var_os(\"SIGN_AS\").unwrap())");
    std::fs::write(std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("main.rs"), text).unwrap();
}

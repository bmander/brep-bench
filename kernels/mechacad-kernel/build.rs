//! Finds every `cases/<category>/<name>.rs` and writes the table the runner looks a case up in.
use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=cases");
    let mut rows = vec![];
    for category in fs::read_dir("cases").unwrap() {
        for file in fs::read_dir(category.unwrap().path()).unwrap() {
            let path = file.unwrap().path();
            let id = path.strip_prefix("cases").unwrap().with_extension("");
            let id = id.to_str().unwrap();
            rows.push(format!(
                r#"("{id}", |_input| include!(concat!(env!("CARGO_MANIFEST_DIR"), "/cases/{id}.rs"))),"#
            ));
        }
    }
    rows.sort_unstable();
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("entries.rs");
    fs::write(out, format!("&[{}]", rows.join("\n"))).unwrap();
}

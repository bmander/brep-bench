//! Finds every `cases/<category>/<name>.rs` and writes the table the runner looks a case up in, and
//! sets `KERNEL_VERSION` to the version and the commit of mechacad-kernel in `Cargo.lock`.
use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=cases");
    println!("cargo:rerun-if-changed=Cargo.lock");
    println!("cargo:rustc-env=KERNEL_VERSION={}", kernel());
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

/// `0.1.0 (2208316)`: what Cargo.lock holds the kernel at, so that `--version` says what was built.
fn kernel() -> String {
    let lock = fs::read_to_string("Cargo.lock").expect("cargo writes Cargo.lock before it builds");
    let package = lock
        .split("[[package]]")
        .find(|p| p.contains("name = \"mechacad-kernel\"\n"))
        .expect("Cargo.lock has mechacad-kernel");
    let field = |name: &str| {
        let line = package.lines().find_map(|l| l.strip_prefix(name));
        line.expect("the package has the field").trim_matches([' ', '=', '"'])
    };
    let (_, commit) = field("source").rsplit_once('#').expect("a git source ends in its commit");
    format!("{} ({})", field("version"), &commit[..7])
}

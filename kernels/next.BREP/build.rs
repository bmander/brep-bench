//! Finds the case implementations and the next.BREP kernel version for the runner.
//!
//! Every `src/cases/<category>/<name_snake>.rs` is one case, `<category>/<name>` with the name's
//! underscores as hyphens, and must define `pub fn build() -> Result<BrepSolid, E>` (or
//! `Result<Vec<BrepSolid>, E>`, for a case of several separate solids), where `E` is
//! a `KernelRefusal`, the kernel's `String` error or, for a case that refuses in its own words, the
//! runner's `Refusal`. This
//! writes `$OUT_DIR/cases.rs`: a module per file (a raw identifier, so `box.rs` is one) and
//! `CASES`, the table from case id to its `build`, its error made a `Refusal`. Adding a case is
//! adding its file.
//!
//! It also sets `KERNEL_VERSION` to the version of `BREP_kernel` in `Cargo.lock`.
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let cases = root.join("src/cases");
    println!("cargo:rerun-if-changed={}", cases.display());

    let mut categories: Vec<_> = fs::read_dir(&cases)
        .expect("src/cases reads")
        .map(|e| e.expect("a directory entry").path())
        .filter(|p| p.is_dir())
        .collect();
    categories.sort();

    let (mut modules, mut table) = (String::new(), String::new());
    for dir in &categories {
        println!("cargo:rerun-if-changed={}", dir.display());
        let category = dir.file_name().unwrap().to_str().expect("a UTF-8 category");
        let mut files: Vec<_> = fs::read_dir(dir)
            .expect("a category reads")
            .map(|e| e.expect("a directory entry").path())
            .filter(|p| p.extension().is_some_and(|x| x == "rs"))
            .collect();
        files.sort();
        writeln!(modules, "pub mod {category} {{").unwrap();
        for file in &files {
            let name = file.file_stem().unwrap().to_str().expect("a UTF-8 name");
            writeln!(
                modules,
                "    #[path = {:?}]\n    pub mod r#{name};",
                file.display().to_string()
            )
            .unwrap();
            writeln!(
                table,
                "    ({:?}, || {category}::r#{name}::build().map(Bodies::bodies).map_err(Refusal::from)),",
                format!("{category}/{}", name.replace('_', "-"))
            )
            .unwrap();
        }
        writeln!(modules, "}}").unwrap();
    }
    let out = Path::new(&std::env::var("OUT_DIR").unwrap()).join("cases.rs");
    let text = format!(
        "{modules}\n/// Every case id and the function that builds it.\npub const CASES: &[(&str, \
         Build)] = &[\n{table}];\n"
    );
    fs::write(out, text).expect("cases.rs writes");

    println!("cargo:rerun-if-changed=Cargo.lock");
    let lock = fs::read_to_string(root.join("Cargo.lock")).unwrap_or_default();
    let version = lock
        .split("[[package]]")
        .find(|p| p.contains("name = \"BREP_kernel\"\n"))
        .and_then(|p| p.lines().find_map(|l| l.strip_prefix("version = \"")))
        .map_or("unknown", |v| v.trim_end_matches('"'));
    println!("cargo:rustc-env=KERNEL_VERSION={version}");

    link_smaller();
}

/// Linker options that make the binary smaller and change no instruction in it: identical
/// functions are kept once (the kernel's generics repeat many), and the unwinding tables are left
/// out (the release profile aborts on a panic, so nothing reads them). Each is passed only if this
/// toolchain's linker takes it and the program it links runs; a linker that does not is left
/// alone, and the binary is then only larger.
fn link_smaller() {
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let script = out.join("no-unwind-tables.ld");
    fs::write(&script, "SECTIONS { /DISCARD/ : { *(.eh_frame) } } INSERT AFTER .text;\n").unwrap();
    let options: [(&str, Vec<String>); 2] = [
        ("identical functions kept once", vec!["-Wl,--icf=all".into()]),
        (
            "unwinding tables left out",
            vec![format!("-Wl,-T,{}", script.display()), "-Wl,--no-eh-frame-hdr".into()],
        ),
    ];
    for (name, args) in options {
        if links_and_runs(&out, &args) {
            for a in &args {
                println!("cargo:rustc-link-arg-bins={a}");
            }
        } else {
            println!("cargo:warning=this linker does not take: {name}");
        }
    }
}

/// Whether a program linked with `args` builds and runs here.
fn links_and_runs(out: &Path, args: &[String]) -> bool {
    if std::env::var("TARGET").ok() != std::env::var("HOST").ok() {
        return false;
    }
    let (src, exe) = (out.join("probe.rs"), out.join("probe"));
    fs::write(&src, "fn main() { println!(\"{}\", std::env::args().count()); }\n").unwrap();
    let mut rustc = std::process::Command::new(std::env::var("RUSTC").unwrap_or_else(|_| "rustc".into()));
    rustc.arg(&src).arg("-o").arg(&exe).args(["-C", "panic=abort", "-C", "opt-level=1"]);
    for a in args {
        rustc.arg("-C").arg(format!("link-arg={a}"));
    }
    let built = rustc.output().is_ok_and(|o| o.status.success());
    built && std::process::Command::new(&exe).output().is_ok_and(|o| o.status.success() && o.stdout == b"1\n")
}

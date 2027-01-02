//! Builds one case with the kernel and writes it as STEP: CASE OUT.stl OUT.step
//!
//! The reply is one line of JSON, as brep-bench's SPEC.md asks. Nothing here
//! knows or reads an expected answer.
mod loose;
mod pick;
mod pipes;
mod solid_in;
mod stock;
mod wall;
use mechacad_kernel::{Build, Placement, Refusal};
use std::{
    env,
    io::{self, Write},
    path::Path,
    time::Instant,
};

/// The commit in Cargo.toml.
const KERNEL: &str = "2208316";
type Entry = (&'static str, fn(Placement) -> Build);
static ENTRIES: &[Entry] = include!(concat!(env!("OUT_DIR"), "/entries.rs"));
/// The numbers of a case. brep-bench changes those of a parameterized case
/// through BREP_BENCH_PARAMS.
fn drawn<const N: usize>(fields: [(&str, f64); N]) -> Result<[f64; N], Refusal> {
    let mut values = fields.map(|(_, v)| v);
    if let Some(raw) = env::var_os("BREP_BENCH_PARAMS") {
        let raw = raw.to_str().ok_or(Refusal::InvalidInput)?;
        let input: std::collections::BTreeMap<String, f64> =
            serde_json::from_str(raw).map_err(|_| Refusal::InvalidInput)?;
        for ((name, _), v) in fields.iter().zip(&mut values) {
            if let Some(&n) = input.get(*name) {
                *v = n
            }
        }
    }
    Ok(values)
}
fn parameters<const N: usize>(
    _family: &'static str,
    fields: [(&str, f64); N],
) -> Result<[f64; N], Refusal> {
    drawn(fields)
}
fn dimensions<const N: usize>(
    _family: &'static str,
    values: [f64; N],
) -> Result<[f64; N], Refusal> {
    Ok(values)
}

fn find(id: &str) -> Option<fn(Placement) -> Build> {
    let i = ENTRIES.binary_search_by_key(&id, |e| e.0).ok()?;
    Some(ENTRIES[i].1)
}

fn answer(build: Option<fn(Placement) -> Build>, step: Option<&Path>) -> Result<(), Refusal> {
    let solid = build.ok_or(Refusal::UnknownCase)?(Placement::IDENTITY)?;
    let step = step.ok_or(Refusal::StepUnavailable)?;
    solid.write_step(step)
}

/// The harness reads the clock while this process is stopped, once before the
/// work and once after it.
fn pause(warm: bool) {
    #[cfg(unix)]
    if warm {
        // SAFETY: raise takes no pointers, and stops only this process.
        unsafe {
            libc::raise(libc::SIGSTOP);
        }
    }
    #[cfg(not(unix))]
    let _ = warm;
}

fn main() -> io::Result<()> {
    let mut args = env::args_os().skip(1);
    let id = args.next().unwrap_or_default();
    if id == "--version" {
        println!("mechacad-kernel 0.1.0 ({})", KERNEL);
        return Ok(());
    }
    let entry = id.to_str().and_then(find);
    let _stl = args.next();
    let step = args.next();
    let warm = env::var_os("BREP_BENCH_WARM").is_some();
    pause(warm);
    let start = Instant::now();
    let result = answer(entry, step.as_deref().map(Path::new));
    let elapsed = start.elapsed().as_secs_f64();
    let timing = if warm {
        format!(r#","seconds":{elapsed}"#)
    } else {
        String::new()
    };
    match result {
        Ok(()) => println!(r#"{{"status":"ok"{timing}}}"#),
        Err(e) => {
            // Sewing calls faces that don't close an invalid boundary.
            let sewn = id.to_str().is_some_and(|id| id.starts_with("sew/"));
            let open = match e {
                Refusal::InvalidBoundary if sewn => r#","declined":"open""#,
                _ => "",
            };
            println!(
                r#"{{"status":"refused","reason":"{}"{open}{timing}}}"#,
                e.reason()
            )
        }
    }
    io::stdout().flush()?;
    pause(warm);
    Ok(())
}

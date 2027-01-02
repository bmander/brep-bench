//! Builds one case with the kernel and writes it as STEP: CASE OUT.stl OUT.step
//!
//! The reply is one line of JSON, as brep-bench's SPEC.md asks. Nothing here
//! knows or reads an expected answer.
mod crossed;
mod enclosure;
mod loose;
mod mesh;
mod pick;
mod pipes;
mod reuleaux;
mod solid_in;
mod stock;
mod wall;
use mechacad_kernel::{Build, Placement, Refusal, Solid, explained};
use serde_json::{Map, Value, json};
use std::{
    cell::Cell,
    env,
    io::{self, Write},
    path::Path,
    time::Instant,
};

type Entry = (&'static str, fn(Placement) -> Build);
static ENTRIES: &[Entry] = include!(concat!(env!("OUT_DIR"), "/entries.rs"));

thread_local! {
    /// Why a case is refused, where its file knows more than the kernel says.
    static WHY: Cell<Option<&'static str>> = const { Cell::new(None) };
    /// Whether the kernel's sewing found that the faces it was given don't close.
    static OPEN: Cell<bool> = const { Cell::new(false) };
}
/// Refuse a case that the kernel has no operation for, and say which one is missing.
fn refuse(why: &'static str) -> Build {
    because(why, Err(Refusal::NotBuiltYet))
}
/// Say what the kernel's refusal of an operation is about, where the kernel only names its kind.
fn because(why: &'static str, build: Build) -> Build {
    if build.is_err() {
        WHY.set(Some(why))
    }
    build
}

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

fn find(id: &str) -> Option<fn(Placement) -> Build> {
    let i = ENTRIES.binary_search_by_key(&id, |e| e.0).ok()?;
    Some(ENTRIES[i].1)
}

/// Why the kernel refused an operation: its name for it, and what the case's file or the kernel
/// itself says more. The kernel tells only when asked beforehand, and asking slows some cases
/// that it builds, so it is asked in a second try of what was refused.
fn told<T>(e: Refusal, again: impl FnOnce() -> Result<T, Refusal>) -> String {
    let more = match WHY.get() {
        Some(why) => Some(why.into()),
        None => explained(again)
            .err()
            .and_then(|(_, why)| why.map(|w| w.to_string())),
    };
    match more {
        Some(more) => format!("{}: {more}", e.reason()),
        None => e.reason().into(),
    }
}

/// What became of a case. It is put into words once the clock has stopped.
enum Answer {
    Written,
    /// Without a STEP file, its measures and triangles; and why the writer declined, if it was asked.
    Measured(Solid, Option<String>),
    Refused(String),
}

fn answer(
    build: Option<fn(Placement) -> Build>,
    stl: Option<&Path>,
    step: Option<&Path>,
) -> Answer {
    let Some(build) = build else {
        return Answer::Refused(Refusal::UnknownCase.reason().into());
    };
    let solid = match build(Placement::IDENTITY) {
        Ok(solid) => solid,
        Err(e) => return Answer::Refused(told(e, || build(Placement::IDENTITY))),
    };
    let declined = match step.map(|step| solid.write_step(step)) {
        Some(Ok(())) => return Answer::Written,
        Some(Err(e)) => Some(told(e, || solid.step_bytes())),
        None => None,
    };
    match stl.map(|stl| mesh::write(&solid, stl)) {
        Some(Err(why)) => Answer::Refused(match declined {
            Some(step) => format!("no STEP: {step}; no triangles: {why}"),
            None => format!("no triangles: {why}"),
        }),
        _ => Answer::Measured(solid, declined),
    }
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
        println!("mechacad-kernel {}", env!("KERNEL_VERSION"));
        return Ok(());
    }
    let entry = id.to_str().and_then(find);
    let stl = args.next();
    let step = args.next();
    let warm = env::var_os("BREP_BENCH_WARM").is_some();
    pause(warm);
    let start = Instant::now();
    let found = answer(
        entry,
        stl.as_deref().map(Path::new),
        step.as_deref().map(Path::new),
    );
    let elapsed = start.elapsed().as_secs_f64();

    let mut reply = Map::new();
    let mut say = |key: &str, value: Value| reply.insert(key.into(), value);
    match found {
        Answer::Written => {
            say("status", json!("ok"));
        }
        Answer::Measured(solid, declined) => {
            say("status", json!("ok"));
            say("volume", json!(solid.measures().volume));
            say("area", json!(solid.measures().area));
            if let Some(why) = declined {
                say("step_error", json!(why));
            }
        }
        Answer::Refused(why) => {
            say("status", json!("refused"));
            say("reason", json!(why));
            if OPEN.get() {
                say("declined", json!("open"));
            }
        }
    }
    if warm {
        say("seconds", json!(elapsed));
    }
    println!("{}", Value::Object(reply));
    io::stdout().flush()?;
    pause(warm);
    Ok(())
}

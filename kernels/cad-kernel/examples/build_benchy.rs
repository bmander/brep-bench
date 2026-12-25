//! cargo run --release --example build_benchy -- [dump] [measures]
//! Builds the integration boat alone: its wall and CPU time, its counts and check, and, where a
//! file is named, its exact dump (`cad_kernel::swept::dump`), to compare two builds by; with
//! `measures`, its volume, area and moments at full precision too (slower than the build).
#[path = "../src/cases/integration/benchy.rs"]
mod benchy;
#[allow(dead_code)]
#[path = "../src/sketch.rs"]
mod sketch;
use cad_kernel::{geom::tolerance, props, swept::dump};
use std::time::Instant;

/// This process's CPU time so far, over every thread, in clock ticks of 10 ms (Linux; 0 elsewhere).
fn cpu() -> f64 {
    let stat = std::fs::read_to_string("/proc/self/stat").unwrap_or_default();
    let after = stat.rsplit(')').next().unwrap_or("");
    after.split_whitespace().skip(11).take(2).filter_map(|x| x.parse::<f64>().ok()).sum::<f64>() / 100.
}

fn main() -> Result<(), String> {
    let (now, before) = (Instant::now(), cpu());
    let b = benchy::build()?;
    println!("built in {:.2} s, {:.2} s of CPU", now.elapsed().as_secs_f64(), cpu() - before);
    println!("{} faces, {} edges, {} vertices, check {:?}",
             b.faces().len(), b.edges().len(), b.vertices().len(), b.check(tolerance(b.size())));
    if let Some(file) = std::env::args().nth(1) {
        std::fs::write(file, dump::write(&b)?).map_err(|e| e.to_string())?;
    }
    if std::env::args().nth(2).as_deref() == Some("measures") {
        let area: f64 = b.faces().iter().map(|f| props::area(&b, f)).sum();
        println!("volume {:?}, area {area:?}", props::volume(&b));
        println!("moments about the origin {:?}", props::moments(&b, [0.; 3], b.size(), [true; 10]));
    }
    Ok(())
}

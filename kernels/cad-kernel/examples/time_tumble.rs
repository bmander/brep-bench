//! Temporary: the tumbling boat's sweep, each stage's time said (SOLVENT_BREP_TIME=1).
#[path = "../src/cases/integration/benchy.rs"]
mod benchy;
#[allow(dead_code)]
#[path = "../src/sketch.rs"]
mod sketch;
use cad_kernel::{swept::shell::sweep, trajectory::Trajectory};
use std::{f64::consts::*, time::Instant};

fn main() -> Result<(), String> {
    let _ = cad_kernel::Context::from_vars(|k| std::env::var_os(k)).set_default();
    let now = Instant::now();
    let boat = benchy::build()?;
    eprintln!("boat {:.2} s", now.elapsed().as_secs_f64());
    let path = Trajectory::bezier_tumble(
        [0., 0., 15.],
        [[0., 0., 15.], [80., 0., 15.], [120., 80., 75.], [200., 80., 75.]],
        [TAU, PI, FRAC_PI_2],
    )?;
    let now = Instant::now();
    let body = sweep(&boat, &path, 5e-7)?;
    eprintln!("{} faces, sweep {:.2} s", body.faces().len(), now.elapsed().as_secs_f64());
    Ok(())
}

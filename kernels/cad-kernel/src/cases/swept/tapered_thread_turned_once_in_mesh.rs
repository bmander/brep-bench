//! A short tapered worm thread turned once in mesh (attempt).
use crate::gears::{in_mesh, tapered_thread, turn};
use cad_kernel::geom::tolerance;
use cad_kernel::swept::door::whole;
use cad_kernel::topo::Brep;
use std::f64::consts::TAU;

pub fn build() -> Result<Brep, String> {
    let at = [0., 30., 6.];
    let thread = tapered_thread(at, 30., 40.)?;
    let path = in_mesh(turn(at, [1., 0., 0.], 1.), 1. / 30.);
    whole(&thread, &path, [0., TAU], tolerance(thread.size()))
        .map_err(|why| format!("the thread's sweep not built: {why:?}"))
}

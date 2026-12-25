//! A thread with a run-out: a bar screwed up a rod, then withdrawn.

use crate::helpers::{box_corners, cylinder_z};
use crate::sweep::screw;
use crate::Refusal;
use occt_gp::{gp, Pnt, Vec3};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;

const ROD_RADIUS: f64 = 5.0;
const ROD_LENGTH: f64 = 20.0;
const LEAD: f64 = 6.0;
const START: f64 = -90.0;
const STOP: f64 = 900.0;
const RUN_OUT: (f64, f64, f64) = (-3.0, 0.0, 0.0);

pub fn build() -> Result<Shape, Refusal> {
    let bar = box_corners(Pnt::new(4.0, -8.0, -1.0), Pnt::new(12.0, 8.0, 1.0))?;
    let rod = cylinder_z(ROD_RADIUS, ROD_LENGTH)?;
    let threaded = sweep_cut(
        &rod,
        &bar,
        &Motion::screw(gp::OZ, LEAD),
        START.to_radians(),
        STOP.to_radians(),
    )?;
    let at_stop = screw(&bar, LEAD, STOP)?;
    let run_out = Motion::slide(Vec3::new(RUN_OUT.0, RUN_OUT.1, RUN_OUT.2));
    Ok(sweep_cut(&threaded, &at_stop, &run_out, 0.0, 1.0)?)
}

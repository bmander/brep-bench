//! A coil spring pushed aslant through a plate.

use crate::helpers::{box_corners, sphere};
use crate::Refusal;
use occt_gp::{Ax1, Dir, Pnt, Vec3};
use occt_solidsweep::{sweep_cut, sweep_solid, Motion};
use occt_topo::Shape;
use std::f64::consts::PI;

pub fn build() -> Result<Shape, Refusal> {
    // the spring: a ball of radius 0.4 screwed three whole turns round the z axis, 1.5 a turn
    let ball = sphere(Pnt::new(2.0, 0.0, -12.0), 0.4)?;
    let z = Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::new(0.0, 0.0, 1.0)?);
    let spring = sweep_solid(&ball, &Motion::screw(z, 1.5), 0.0, 6.0 * PI)?;
    let plate = box_corners(Pnt::new(-15.0, -15.0, 0.0), Pnt::new(15.0, 15.0, 4.0))?;
    Ok(sweep_cut(
        &plate,
        &spring,
        &Motion::slide(Vec3::new(3.0, 1.0, 18.0)),
        0.0,
        1.0,
    )?)
}

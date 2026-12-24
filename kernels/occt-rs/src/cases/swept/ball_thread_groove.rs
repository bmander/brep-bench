use crate::helpers::{cylinder_z, sphere};
use crate::Refusal;
use occt_gp::{gp, Pnt};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;
use std::f64::consts::TAU;

const ROD_RADIUS: f64 = 5.0;
const ROD_LENGTH: f64 = 20.0;
const HELIX_RADIUS: f64 = 5.0;
const HELIX_START: f64 = -2.0;
const PITCH: f64 = 4.0;
const TURNS: f64 = 6.0;
const BALL_RADIUS: f64 = 1.0;

pub fn build() -> Result<Shape, Refusal> {
    let ball = sphere(Pnt::new(HELIX_RADIUS, 0.0, HELIX_START), BALL_RADIUS)?;
    let rod = cylinder_z(ROD_RADIUS, ROD_LENGTH)?;
    let motion = Motion::screw(gp::OZ, PITCH);
    Ok(sweep_cut(&rod, &ball, &motion, 0.0, TURNS * TAU)?)
}

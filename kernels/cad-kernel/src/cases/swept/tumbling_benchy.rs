//! The solid #3DBenchy fills as it tumbles: about the lines through o = (0, 0, 15) parallel to x,
//! y and z it turns by 360°·t, 180°·t and 90°·t in that order, and is then slid so that o is at
//! c(t), the cubic Bézier curve over (0, 0, 15), (80, 0, 15), (120, 80, 75) and (200, 80, 75), as
//! t runs from 0 to 1. A challenge: the boat is the one `integration/benchy` builds, by the same
//! code.
//!
//! Use the kernel's resolution-controlled sweep. The motion is analytic
//! and the output is a fitted spline solid.
use super::super::integration::benchy;
use cad_kernel::swept::coverage::{sweep, Resolution};
use cad_kernel::topo::Brep;
use cad_kernel::trajectory::Trajectory;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

pub fn build() -> Result<Brep, String> {
    let boat = benchy::build()?;
    let path = Trajectory::bezier_tumble(
        [0., 0., 15.],
        [[0., 0., 15.], [80., 0., 15.], [120., 80., 75.], [200., 80., 75.]],
        [TAU, PI, FRAC_PI_2],
    )?;
    let resolution = Resolution { sag: 0.00025, intervals: 1500, pitch: 0.15, stride: 10 };
    sweep(&boat, &path, [0., 1.], resolution).map_err(String::from)
}

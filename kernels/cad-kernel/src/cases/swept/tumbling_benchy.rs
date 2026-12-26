//! The solid #3DBenchy fills as it tumbles: about the lines through o = (0, 0, 15) parallel to x,
//! y and z it turns by 360°·t, 180°·t and 90°·t in that order, and is then slid so that o is at
//! c(t), the cubic Bézier curve over (0, 0, 15), (80, 0, 15), (120, 80, 75) and (200, 80, 75), as
//! t runs from 0 to 1. A challenge: the boat is the one `integration/benchy` builds, by the same
//! code.
//!
//! The kernel traces where the sheets of the boundary meet on the boat and its motion themselves,
//! and fits each sheet between those trims once, to a third of a micrometre. The boat's own edges
//! lie within half a nanometre of its faces, which is what the last argument allows.
use super::super::integration::benchy;
use cad_kernel::swept::shell::sweep;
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
    sweep(&boat, &path, 5e-7).map_err(String::from)
}

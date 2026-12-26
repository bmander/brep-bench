//! A tilted box pushed aslant wholly through a plate.

use crate::helpers::{box_axes, box_corners};
use crate::Refusal;
use occt_gp::{Ax2, Dir, Pnt, Vec3};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;

const CENTRE: [f64; 3] = [-2.0, -1.0, -8.0];
const E1: [f64; 3] = [2.0 / 3.0, 1.0 / 3.0, 2.0 / 3.0];
const E2: [f64; 3] = [-2.0 / 3.0, 2.0 / 3.0, 1.0 / 3.0];
const E3: [f64; 3] = [1.0 / 3.0, 2.0 / 3.0, -2.0 / 3.0];
const HALF: [f64; 3] = [2.0, 1.5, 1.0];
const PUSH: (f64, f64, f64) = (4.0, 2.0, 18.0);

pub fn build() -> Result<Shape, Refusal> {
    let corner = Pnt::new(
        CENTRE[0] - HALF[0] * E1[0] - HALF[1] * E2[0] + HALF[2] * E3[0],
        CENTRE[1] - HALF[0] * E1[1] - HALF[1] * E2[1] + HALF[2] * E3[1],
        CENTRE[2] - HALF[0] * E1[2] - HALF[1] * E2[2] + HALF[2] * E3[2],
    );
    let frame = Ax2::new(
        corner,
        Dir::new(-E3[0], -E3[1], -E3[2])?,
        Dir::new(E1[0], E1[1], E1[2])?,
    )?;
    let tool = box_axes(frame, 2.0 * HALF[0], 2.0 * HALF[1], 2.0 * HALF[2])?;
    let push: (f64, f64, f64) = PUSH;
    let motion = Motion::slide(Vec3::new(push.0, push.1, push.2));
    let plate = box_corners(Pnt::new(-15.0, -15.0, 0.0), Pnt::new(15.0, 15.0, 4.0))?;
    Ok(sweep_cut(&plate, &tool, &motion, 0.0, 1.0)?)
}

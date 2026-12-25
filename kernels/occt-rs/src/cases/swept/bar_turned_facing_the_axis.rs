//! A curved block cut by a bar's side facing the axis squarely.

use crate::helpers::box_axes;
use crate::sweep::{ring_sector, turn};
use crate::Refusal;
use occt_gp::{Ax1, Ax2, Dir, Pnt, D};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;

const THICK: f64 = 3.0;
const HALF_WIDTH: f64 = 2.0;
const HALF_LENGTH: f64 = 3.0;
const START: f64 = -140.0;
const STOP: f64 = 140.0;

pub fn build() -> Result<Shape, Refusal> {
    let lean = 20.0_f64.to_radians();
    let u = (lean.cos(), 0.0, -lean.sin());
    let along = (lean.sin(), 0.0, lean.cos());
    let corner = Pnt::new(
        10.0 - HALF_LENGTH * along.0,
        -HALF_WIDTH,
        -HALF_LENGTH * along.2,
    );
    let frame = Ax2::new(
        corner,
        Dir::new(along.0, along.1, along.2)?,
        Dir::new(u.0, u.1, u.2)?,
    )?;
    let oz = Ax1::from_d(D::Z);
    let bar = box_axes(frame, THICK, 2.0 * HALF_WIDTH, 2.0 * HALF_LENGTH)?;
    let bar = turn(&bar, oz, START)?;
    Ok(sweep_cut(
        &ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?,
        &bar,
        &Motion::turn(oz),
        0.0,
        (STOP - START).to_radians(),
    )?)
}

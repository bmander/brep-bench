//! Two beads, threaded side by side on a wheel, slid through a rod.

use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax2, Pnt, Vec3, D};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;

const ROD_RADIUS: f64 = 5.0;
const ROD_LENGTH: f64 = 20.0;
const FIRST_CENTRE: (f64, f64, f64) = (11.5, 0.0, -9.0);
const FIRST_TUBE: f64 = 2.0;
const SECOND_CENTRE: (f64, f64, f64) = (11.5, 1.5, -9.0);
const SECOND_TUBE: f64 = 1.5;
const WHEEL_RADIUS: f64 = 6.0;
const SLIDE: (f64, f64, f64) = (0.0, 0.0, 40.0);

pub fn build() -> Result<Shape, Refusal> {
    let mut beads = Vec::with_capacity(2);
    for (c, tube) in [(FIRST_CENTRE, FIRST_TUBE), (SECOND_CENTRE, SECOND_TUBE)] {
        let centre = Pnt::new(c.0, c.1, c.2);
        beads.push(torus(Ax2::from_pnt_d(centre, D::Y), WHEEL_RADIUS, tube)?);
    }
    let tool = fuse(&beads[0], &beads[1])?;
    let rod = cylinder_z(ROD_RADIUS, ROD_LENGTH)?;
    Ok(sweep_cut(
        &rod,
        &tool,
        &Motion::slide(Vec3::new(SLIDE.0, SLIDE.1, SLIDE.2)),
        0.0,
        1.0,
    )?)
}

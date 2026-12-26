//! A core drill pushed along its leaning axis through a plate.

use crate::helpers::{box_corners, cut, cylinder};
use crate::Refusal;
use occt_gp::{Ax2, Dir, Pnt, Vec3};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;

const CENTRE: (f64, f64, f64) = (0.0, 0.0, 2.0);
const OUTER: f64 = 2.5;
const INNER: f64 = 1.5;
const FROM: f64 = -18.0;
const TO: f64 = -6.0;
const PUSH: f64 = 24.0;

pub fn build() -> Result<Shape, Refusal> {
    let lean = 30.0_f64.to_radians();
    let u = (lean.sin(), 0.0, lean.cos());
    let foot = Pnt::new(
        CENTRE.0 + FROM * u.0,
        CENTRE.1 + FROM * u.1,
        CENTRE.2 + FROM * u.2,
    );
    let axis = Ax2::from_pnt_dir(foot, Dir::new(u.0, u.1, u.2)?);
    let outer = cylinder(axis, OUTER, TO - FROM)?;
    let inner = cylinder(axis, INNER, TO - FROM)?;
    let tube = cut(&outer, &inner)?;
    let push: (f64, f64, f64) = (PUSH * u.0, PUSH * u.1, PUSH * u.2);
    let motion = Motion::slide(Vec3::new(push.0, push.1, push.2));
    let plate = box_corners(Pnt::new(-10.0, -10.0, 0.0), Pnt::new(10.0, 10.0, 4.0))?;
    Ok(sweep_cut(&plate, &tube, &motion, 0.0, 1.0)?)
}

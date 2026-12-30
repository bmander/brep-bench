//! The annulus revolved on the cubic B-spline of the case's five control points, less the window:
//! the loop of two cubics and two straight ends in the plane x = 1, extruded to x = 5.
use crate::solids::boolean::cut;
use crate::solids::p;
use crate::solids::revolved_wall::{annulus, control_point_wall};
use crate::solids::sweep::bezier;
use crate::Refusal;
use brep_kernel::{extrude_profile_brep, make_line, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let q = |y: f64, z: f64| p(1.0, y, z);
    let rim = [bezier(&[q(-0.6, 1.2), q(-0.2, 1.0), q(0.2, 1.0), q(0.6, 1.2)])?,
        make_line(q(0.6, 1.2), q(0.6, 2.8))?,
        bezier(&[q(0.6, 2.8), q(0.2, 3.0), q(-0.2, 3.0), q(-0.6, 2.8)])?,
        make_line(q(-0.6, 2.8), q(-0.6, 1.2))?];
    let window = extrude_profile_brep(&rim, p(1.0, 0.0, 0.0), 4.0)?;
    Ok(cut(&annulus(control_point_wall()?)?, &window)?)
}

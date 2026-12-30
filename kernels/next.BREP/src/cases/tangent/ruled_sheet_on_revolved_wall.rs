//! The annulus revolved on the cubic B-spline of the case's five control points, the root block
//! united with it, and then the fin: the region between the generatrix and x = 5, extruded along y.
use crate::solids::boolean::union;
use crate::solids::p;
use crate::solids::revolved_wall::{annulus, control_point_wall};
use crate::Refusal;
use brep_kernel::{extrude_profile_brep, make_box_brep, make_line, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let wall = control_point_wall()?;
    let (a, b, c, d) = (p(3.0, 0.0, 0.0), p(5.0, 0.0, 0.0), p(5.0, 0.0, 4.0), p(3.0, 0.0, 4.0));
    let profile = [make_line(a, b)?, make_line(b, c)?, make_line(c, d)?, wall.reversed()?];
    let fin = extrude_profile_brep(&profile, p(0.0, 1.0, 0.0), 2.0)?;
    let root = make_box_brep(p(2.5, -1.0, 0.0), 2.5, 1.0, 4.0)?;
    let ring = annulus(wall)?;
    Ok(union(&union(&ring, &root)?, &fin)?)
}

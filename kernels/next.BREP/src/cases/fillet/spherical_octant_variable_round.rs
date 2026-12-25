//! The positive octant of the spherical wall 2 ≤ |p| ≤ 8, its radial edge along +z rounded by the
//! rolling ball of radius λ/2 about λ(1/2, 1/2, 1/√2), run out to both spheres.
//!
//! The kernel's variable-radius fillet makes the round whose sections square to the edge are circles.
//! A ball that grows as it rolls sweeps another cone, the circular one about the line of its centres,
//! whose sections square to the edge are ellipses. So the corner is cut away as the case describes it:
//! everything on radial lines between the pole and the cone's arc. Square to the edge at height z that
//! is the corner between the two flats and the ellipse's arc from (z/√2, 0) to (0, z/√2), tangent to
//! both, a rational quadratic with its middle pole on the edge and the weight √3/2 (it passes 45° − 30°
//! from the edge); every section is the same up to its distance from the centre, so the cutter is the
//! ruled loft between two of them, one below the inner sphere and one above the outer.
use crate::solids::boolean::{common, cut};
use crate::solids::p;
use crate::solids::sweep::rational_bezier;
use crate::Refusal;
use brep_kernel::{loft_profile_brep, make_box_brep, make_line, make_sphere_brep, BrepSolid};
use std::f64::consts::FRAC_1_SQRT_2;

pub fn build() -> Result<BrepSolid, Refusal> {
    let (o, z) = (p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0));
    let octant = common(&make_sphere_brep(o, 8.0, z)?, &make_box_brep(o, 9.0, 9.0, 9.0)?)?;
    let wall = cut(&octant, &make_sphere_brep(o, 2.0, z)?)?;
    let section = |z: f64| -> Result<_, String> {
        let (edge, x, y) = (p(0.0, 0.0, z), p(z * FRAC_1_SQRT_2, 0.0, z), p(0.0, z * FRAC_1_SQRT_2, z));
        Ok(vec![make_line(edge, x)?, rational_bezier(&[x, edge, y], &[1.0, 0.75f64.sqrt(), 1.0])?,
            make_line(y, edge)?])
    };
    Ok(cut(&wall, &loft_profile_brep(&[section(1.0)?, section(9.0)?])?)?)
}

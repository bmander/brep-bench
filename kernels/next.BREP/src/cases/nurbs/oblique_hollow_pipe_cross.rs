//! Two pipes 60 long centred on the origin, of radii 6 and 4, one along z and the other `angle`
//! degrees from it toward +x: their outsides united, and both passages bored through the union, each
//! by a cylinder running past its pipe's ends. The first outside is one NURBS face, the rational
//! quadratic circle of four quarter spans starting `seam` degrees round from +x.
use crate::params::param;
use crate::solids::boolean::{cut, union};
use crate::solids::nurbs::{nurbs_cylinder, CIRCLE_FROM_X};
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{make_cylinder_brep, BrepSolid, Vec3};

pub fn build() -> Result<BrepSolid, Refusal> {
    let (angle, seam) = (param("angle", 37.0).to_radians(), param("seam", 0.0).to_radians());
    let (s, c) = seam.sin_cos();
    let circle = CIRCLE_FROM_X.map(|(x, y)| (c * x - s * y, s * x + c * y));
    let (z, slant) = (p(0.0, 0.0, 1.0), p(angle.sin(), 0.0, angle.cos()));
    let bar = |axis: Vec3, radius: f64, half: f64| make_cylinder_brep(axis.scale(-half), axis, radius, 2.0 * half);
    let outside = union(&nurbs_cylinder(6.0, -30.0, 30.0, &circle)?, &bar(slant, 6.0, 30.0)?)?;
    Ok(cut(&cut(&outside, &bar(z, 4.0, 31.0)?)?, &bar(slant, 4.0, 31.0)?)?)
}

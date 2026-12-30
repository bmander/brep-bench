//! The annulus and the fin of the cases on a revolved spline wall.
use super::boolean::union;
use super::sweep::bezier;
use super::p;
use crate::Refusal;
use brep_kernel::{extrude_profile_brep, make_line, revolve_profile_brep, BrepSolid, NurbsCurve, Vec3, Vec4};
use std::f64::consts::TAU;

/// The cubic B-spline of five control points on clamped uniform knots.
pub fn cubic_of_five(points: [Vec3; 5]) -> Result<NurbsCurve, String> {
    let poles = points.iter().map(|&q| Vec4::from_point(q, 1.0)).collect();
    NurbsCurve::new(3, vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0], poles)
}

/// The generatrix with the control points (3, 0), (3.35, 1), (3.4, 2), (3.35, 3) and (3, 4).
pub fn control_point_wall() -> Result<NurbsCurve, String> {
    cubic_of_five([p(3.0, 0.0, 0.0), p(3.35, 0.0, 1.0), p(3.4, 0.0, 2.0), p(3.35, 0.0, 3.0), p(3.0, 0.0, 4.0)])
}

/// The "not-a-knot" generatrix, radius 3.4 - |z - 2|^3 / 20: linear in z, so its control points
/// stand at the heights 0, 2/3, 2, 10/3 and 4, and the radii there are the cubics' polar values.
pub fn interpolated_wall() -> Result<NurbsCurve, String> {
    cubic_of_five([p(3.0, 0.0, 0.0), p(3.4, 0.0, 2.0 / 3.0), p(3.4, 0.0, 2.0), p(3.4, 0.0, 10.0 / 3.0), p(3.0, 0.0, 4.0)])
}

/// The annulus of inner radius 2 from z = 0 to 4 whose outer wall `generatrix` sweeps.
pub fn annulus(generatrix: NurbsCurve) -> Result<BrepSolid, Refusal> {
    let (a, b, c, d) = (p(2.0, 0.0, 0.0), p(3.0, 0.0, 0.0), p(3.0, 0.0, 4.0), p(2.0, 0.0, 4.0));
    let region = [make_line(a, b)?, generatrix, make_line(c, d)?, make_line(d, a)?];
    Ok(revolve_profile_brep(&region, p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), TAU)?)
}

/// The half width of the fin at `x`.
pub fn half_width(x: f64) -> f64 {
    0.3 + 0.15 * (x - 2.5) - 0.075 * (x - 2.5) * (x - 3.5) - 0.05 * (x - 2.5) * (x - 3.5) * (x - 4.5)
}

/// The annulus with the spline-sided fin united, and the middles of the fin's two root edges.
pub fn finned_annulus() -> Result<(BrepSolid, [Vec3; 2]), Refusal> {
    // each side's Bezier heights: the ends, and a third of the way along their slopes 1/8, -7/16
    let (b1, b2) = (0.3 + 2.5 / 24.0, 0.3 + 2.5 * 7.0 / 48.0);
    let (x1, x2) = (2.5 + 2.5 / 3.0, 2.5 + 5.0 / 3.0);
    let (a, b, c, d) = (p(2.5, -0.3, 1.0), p(5.0, -0.3, 1.0), p(5.0, 0.3, 1.0), p(2.5, 0.3, 1.0));
    let plan = [bezier(&[a, p(x1, -b1, 1.0), p(x2, -b2, 1.0), b])?, make_line(b, c)?,
        bezier(&[c, p(x2, b2, 1.0), p(x1, b1, 1.0), d])?, make_line(d, a)?];
    let fin = extrude_profile_brep(&plan, p(0.0, 0.0, 1.0), 2.0)?;
    let solid = union(&annulus(interpolated_wall()?)?, &fin)?;
    // where a side meets the wall's circle of radius 3.4 at z = 2
    let (mut low, mut high) = (2.5_f64, 3.4_f64);
    for _ in 0..60 {
        let x = 0.5 * (low + high);
        if x.hypot(half_width(x)) < 3.4 { low = x } else { high = x }
    }
    Ok((solid, [p(low, half_width(low), 2.0), p(low, -half_width(low), 2.0)]))
}

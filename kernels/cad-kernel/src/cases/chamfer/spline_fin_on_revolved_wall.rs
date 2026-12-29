//! A spline-sided fin (plan profile x 2.5 to 5, spline sides bowing to y = ±0.45, extruded
//! z 1 to 3) united with an annulus whose outer wall is a surface of revolution with a spline
//! generatrix (radius 3 at z 0, 3.4 at z 2, 3 at z 4; inner radius 2), the two root edges where
//! the fin's spline sides meet the revolved wall chamfered with a leg of 0.05 on each face: the flat
//! ruled between the offset curves on the spline side and on the revolved wall.
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{prism, revolve, Profile, ProfileEdge};
use cad_kernel::fillet::flat_along;
use cad_kernel::geom::V;
use cad_kernel::nurbs::interpolate;
use cad_kernel::topo::Brep;
use std::sync::Arc;

/// The cubic spline through `pts` at the increasing parameters `t`. `interpolate` averages its
/// knots, so five points at 0 to 4 have their one inner knot at 2, and four points have none.
fn spline(pts: Vec<V>, t: &[f64]) -> Result<ProfileEdge, String> {
    let curve = interpolate(&pts, t, 3).ok_or("the spline was not interpolated")?;
    Ok(ProfileEdge::Spline(Arc::new(curve)))
}

pub fn build() -> Result<Brep, String> {
    let annulus_profile = Profile {
        origin: [0.0, 0.0, 0.0],
        normal: [0.0, -1.0, 0.0],
        loops: vec![vec![
            ProfileEdge::Line { a: [2.0, 0.0, 0.0], b: [3.0, 0.0, 0.0] },
            spline(vec![
                [3.0, 0.0, 0.0],
                [3.35, 0.0, 1.0],
                [3.4, 0.0, 2.0],
                [3.35, 0.0, 3.0],
                [3.0, 0.0, 4.0],
            ], &[0.0, 1.0, 2.0, 3.0, 4.0])?, // by z
            ProfileEdge::Line { a: [3.0, 0.0, 4.0], b: [2.0, 0.0, 4.0] },
            ProfileEdge::Line { a: [2.0, 0.0, 4.0], b: [2.0, 0.0, 0.0] },
        ]],
        names: vec![],
    };
    let annulus = revolve(&annulus_profile, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0],
                          std::f64::consts::TAU)?;
    let fin_profile = Profile {
        origin: [0.0, 0.0, 0.0],
        normal: [0.0, 0.0, 1.0],
        loops: vec![vec![
            spline(vec![[2.5, -0.3, 0.0], [3.5, -0.45, 0.0], [4.5, -0.45, 0.0], [5.0, -0.3, 0.0]],
                   &[2.5, 3.5, 4.5, 5.0])?, // by x
            ProfileEdge::Line { a: [5.0, -0.3, 0.0], b: [5.0, 0.3, 0.0] },
            spline(vec![[5.0, 0.3, 0.0], [4.5, 0.45, 0.0], [3.5, 0.45, 0.0], [2.5, 0.3, 0.0]],
                   &[-5.0, -4.5, -3.5, -2.5])?, // by −x, as this side runs back
            ProfileEdge::Line { a: [2.5, 0.3, 0.0], b: [2.5, -0.3, 0.0] },
        ]],
        names: vec![],
    };
    let fin = prism(&fin_profile, 1.0, 3.0)?;
    let body = combined(&annulus, &fin, Op::Union, 1e-7)?;
    // the root edges: where the fin's spline sides cross the revolved wall, near x = 3.35,
    // y = ±0.45, z = 2. Round each at 0.05; a revolution face has no offset read yet in
    // cad-kernel 0.44.0, so this refuses, naming the wall.
    // the root edges: where the fin's spline sides cross the revolved wall, near x = 3.35,
    // y = ±0.45, z = 2. Chamfer each with legs 0.05 on both faces: the flat piece flat_along
    // cuts, united back for a concave edge. A revolution face has no offset read yet in
    // cad-kernel 0.44.0, so this refuses, naming the wall.
    let mut body = body;
    for at in [[3.35, 0.45, 2.0], [3.35, -0.45, 2.0]] {
        let piece = flat_along(&body, at, [0.05, 0.05], None, 1e-7)?;
        body = combined(&body, &piece, Op::Union, 1e-7)?;
    }
    Ok(body)
}

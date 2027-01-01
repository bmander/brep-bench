//! A spline-sided fin (plan profile x 2.5 to 5, spline sides bowing to y = ±0.45, extruded
//! z 1 to 3) united with an annulus whose outer wall is a surface of revolution with a spline
//! generatrix (radius 3 at z 0, 3.4 at z 2, 3 at z 4; inner radius 2), the two root edges where
//! the fin's spline sides meet the revolved wall rounded to radius 0.05: the ball rolled along
//! each root edge touching both faces, its centre on the offset of the revolved wall.
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{prism, revolve, Profile, ProfileEdge};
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

fn unrounded() -> Result<Brep, String> {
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
    Ok(combined(&annulus, &fin, Op::Union, 1e-7)?)
}

/// Each root joins the revolved wall to one extruded spline side. Order the
/// pieces from the lower trim to the upper one and check their shared vertices.
fn root_edges(body: &Brep) -> Result<[Vec<usize>; 2], String> {
    let mut sides = [Vec::new(), Vec::new()];
    for (index, uses) in body.uses().iter().enumerate() {
        let [a, b] = uses.as_slice() else {
            continue;
        };
        let kind = |u: &cad_kernel::topo::EdgeUse| body.face(u.face).surface.kind();
        if !matches!([kind(a), kind(b)], ["revolution", "extrusion"] | ["extrusion", "revolution"]) {
            continue;
        }
        let edge = &body.edges()[index];
        let middle = edge.point((edge.t[0] + edge.t[1]) / 2.0, body.vertices());
        let mut ends = edge.v;
        let z = |vertex: cad_kernel::topo::VertexId| body.vertices()[vertex.index()].point()[2];
        ends.sort_by(|a, b| z(*a).total_cmp(&z(*b)));
        sides[usize::from(middle[1] > 0.0)].push((index, ends, ends.map(z)));
    }
    let mut roots = [Vec::new(), Vec::new()];
    for (side, mut chain) in sides.into_iter().enumerate() {
        chain.sort_by(|a, b| a.2[0].total_cmp(&b.2[0]));
        let from = chain.first().map(|piece| piece.2[0]);
        let to = chain.last().map(|piece| piece.2[1]);
        if !from.is_some_and(|z| (z - 1.0).abs() <= 1e-7)
            || !to.is_some_and(|z| (z - 3.0).abs() <= 1e-7)
            || chain.windows(2).any(|pair| pair[0].1[1] != pair[1].1[0])
        {
            return Err(format!("spline-fin root {side} does not run continuously from z=1 to z=3"));
        }
        roots[side] = chain.into_iter().map(|piece| piece.0).collect();
    }
    Ok(roots)
}

pub fn build() -> Result<Brep, String> {
    let body = unrounded()?;
    let edges: Vec<_> = root_edges(&body)?.into_iter().flatten().collect();
    Ok(cad_kernel::rounded(&body, &edges, 0.05, 1e-7)?)
}

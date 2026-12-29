//! A prism z 0 to 2 on a loop of two spline sides closed at each end by a composite cubic
//! closure, tangent to both sides and tangent-continuous at its apex: the boundary curve is
//! tangent-continuous everywhere, its curvature jumping at the junctions.
use cad_kernel::build::{prism, Profile, ProfileEdge};
use cad_kernel::geom::V;
use cad_kernel::nurbs::{interpolate, BSpline};
use cad_kernel::topo::Brep;
use std::sync::Arc;

fn side(pts: [V; 4]) -> Result<BSpline, String> {
    interpolate(&pts, &[0.0, 3.0, 6.0, 9.0], 3).ok_or_else(|| "the side was not interpolated".into())
}

fn unit(v: V) -> V {
    let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    [v[0] / n, v[1] / n, v[2] / n]
}

fn closure(from: V, tangent: V, apex: V, vertical: f64) -> Result<ProfileEdge, String> {
    let t = unit(tangent);
    let poles = vec![
        from,
        [from[0] + t[0], from[1] + t[1], 0.0],
        [apex[0], apex[1] + vertical, 0.0],
        apex,
    ];
    let curve = BSpline::new(3, vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], poles)?;
    Ok(ProfileEdge::Spline(Arc::new(curve)))
}

fn closure_to(apex: V, vertical: f64, to: V, tangent: V) -> Result<ProfileEdge, String> {
    let t = unit(tangent);
    let poles = vec![
        apex,
        [apex[0], apex[1] + vertical, 0.0],
        [to[0] - t[0], to[1] - t[1], 0.0],
        to,
    ];
    let curve = BSpline::new(3, vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], poles)?;
    Ok(ProfileEdge::Spline(Arc::new(curve)))
}

pub fn build() -> Result<Brep, String> {
    let lower = side([[0.0, 0.0, 0.0], [3.0, -0.4, 0.0], [6.0, -0.4, 0.0], [9.0, 0.0, 0.0]])?;
    let upper = side([[9.0, 2.0, 0.0], [6.0, 2.4, 0.0], [3.0, 2.4, 0.0], [0.0, 2.0, 0.0]])?;
    // end tangents: lower leaves (9,0) heading +x-ish, arrives (0,0) from +x; upper likewise
    let (_, dl_end) = lower.d1(9.0);
    let (_, dl_start) = lower.d1(0.0);
    let (_, du_end) = upper.d1(9.0);
    let (_, du_start) = upper.d1(0.0);
    let profile = Profile {
        origin: [0.0, 0.0, 0.0],
        normal: [0.0, 0.0, 1.0],
        loops: vec![vec![
            ProfileEdge::Spline(Arc::new(lower)),
            closure([9.0, 0.0, 0.0], dl_end, [10.0, 1.0, 0.0], -1.0)?,
            closure_to([10.0, 1.0, 0.0], 1.0, [9.0, 2.0, 0.0], du_start)?,
            ProfileEdge::Spline(Arc::new(upper)),
            closure([0.0, 2.0, 0.0], du_end, [-1.0, 1.0, 0.0], 1.0)?,
            closure_to([-1.0, 1.0, 0.0], -1.0, [0.0, 0.0, 0.0], dl_start)?,
        ]],
        names: vec![],
    };
    Ok(prism(&profile, 0.0, 2.0)?)
}

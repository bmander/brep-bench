//! A spline window cut through a revolved wall: the annulus (inner radius 2, spline-generatrix
//! outer wall) minus a spline-loop prism swept along +x through the wall where its seam lies,
//! breaking into the bore.
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{prism, revolve, Profile, ProfileEdge};
use cad_kernel::geom::V;
use cad_kernel::nurbs::BSpline;
use cad_kernel::topo::Brep;
use std::sync::Arc;

fn spline(pts: Vec<V>) -> Result<ProfileEdge, String> {
    // clamped uniform knots for the given control points
    let n = pts.len();
    let mut knots = vec![0.0; 4];
    for i in 1..n - 3 {
        knots.push(i as f64);
    }
    knots.extend(vec![(n - 3) as f64; 4]);
    Ok(ProfileEdge::Spline(Arc::new(BSpline::new(3, knots, pts)?)))
}

pub fn build() -> Result<Brep, String> {
    let annulus_profile = Profile {
        origin: [0.0, 0.0, 0.0],
        normal: [0.0, -1.0, 0.0],
        loops: vec![vec![
            ProfileEdge::Line { a: [2.0, 0.0, 0.0], b: [3.0, 0.0, 0.0] },
            spline(vec![[3.0, 0.0, 0.0], [3.35, 0.0, 1.0], [3.4, 0.0, 2.0],
                        [3.35, 0.0, 3.0], [3.0, 0.0, 4.0 ]])?,
            ProfileEdge::Line { a: [3.0, 0.0, 4.0], b: [2.0, 0.0, 4.0] },
            ProfileEdge::Line { a: [2.0, 0.0, 4.0], b: [2.0, 0.0, 0.0] },
        ]],
        names: vec![],
    };
    let annulus = revolve(&annulus_profile, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0],
                          std::f64::consts::TAU)?;
    let window_profile = Profile {
        origin: [1.0, 0.0, 0.0],
        normal: [1.0, 0.0, 0.0],
        loops: vec![vec![
            spline(vec![[1.0, -0.6, 1.2], [1.0, -0.2, 1.0], [1.0, 0.2, 1.0], [1.0, 0.6, 1.2 ]])?,
            ProfileEdge::Line { a: [1.0, 0.6, 1.2], b: [1.0, 0.6, 2.8] },
            spline(vec![[1.0, 0.6, 2.8], [1.0, 0.2, 3.0], [1.0, -0.2, 3.0], [1.0, -0.6, 2.8 ]])?,
            ProfileEdge::Line { a: [1.0, -0.6, 2.8], b: [1.0, -0.6, 1.2] },
        ]],
        names: vec![],
    };
    let window = prism(&window_profile, 0.0, 4.0)?;
    Ok(combined(&annulus, &window, Op::Cut, 1e-7)?)
}

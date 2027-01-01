//! A ruled sheet tangent to a revolved wall along its generatrix: the spline-generatrix annulus
//! united with a fin swept along y whose left face is the generatrix swept along y, tangent to
//! the wall along the generatrix curve in the plane y = 0, and with the fin's root, a block that
//! joins it to the annulus.
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{block, prism, revolve, Profile, ProfileEdge};
use cad_kernel::nurbs::BSpline;
use cad_kernel::topo::Brep;
use std::sync::Arc;

fn generatrix() -> Result<ProfileEdge, String> {
    let poles = vec![
        [3.0, 0.0, 0.0], [3.35, 0.0, 1.0], [3.4, 0.0, 2.0], [3.35, 0.0, 3.0], [3.0, 0.0, 4.0],
    ];
    let curve = BSpline::new(3, vec![0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 2.0, 2.0, 2.0], poles)?;
    Ok(ProfileEdge::Spline(Arc::new(curve)))
}

pub fn build() -> Result<Brep, String> {
    let annulus_profile = Profile {
        origin: [0.0, 0.0, 0.0],
        normal: [0.0, -1.0, 0.0],
        loops: vec![vec![
            ProfileEdge::Line { a: [2.0, 0.0, 0.0], b: [3.0, 0.0, 0.0] },
            generatrix()?,
            ProfileEdge::Line { a: [3.0, 0.0, 4.0], b: [2.0, 0.0, 4.0] },
            ProfileEdge::Line { a: [2.0, 0.0, 4.0], b: [2.0, 0.0, 0.0] },
        ]],
        names: vec![],
    };
    let annulus = revolve(&annulus_profile, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0],
                          std::f64::consts::TAU)?;
    let fin_profile = Profile {
        origin: [0.0, 0.0, 0.0],
        normal: [0.0, 1.0, 0.0],
        loops: vec![vec![
            ProfileEdge::Line { a: [3.0, 0.0, 0.0], b: [5.0, 0.0, 0.0] },
            ProfileEdge::Line { a: [5.0, 0.0, 0.0], b: [5.0, 0.0, 4.0] },
            ProfileEdge::Line { a: [5.0, 0.0, 4.0], b: [3.0, 0.0, 4.0] },
            // the generatrix walked downward, as the loop's left side
            {
                let poles = vec![
                    [3.0, 0.0, 4.0], [3.35, 0.0, 3.0], [3.4, 0.0, 2.0],
                    [3.35, 0.0, 1.0], [3.0, 0.0, 0.0],
                ];
                let curve = BSpline::new(
                    3, vec![0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 2.0, 2.0, 2.0], poles)?;
                ProfileEdge::Spline(Arc::new(curve))
            },
        ]],
        names: vec![],
    };
    let fin = prism(&fin_profile, 0.0, 2.0)?;
    let root = block([2.5, -1.0, 0.0], [5.0, 0.0, 4.0])?;
    // Use the bodies' model tolerance for the tangent union and its trim curves.
    let rooted = combined(&fin, &root, Op::Union, 0.0)?;
    Ok(combined(&annulus, &rooted, Op::Union, 0.0)?)
}

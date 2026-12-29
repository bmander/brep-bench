//! An annulus about z (inner radius 2, outer wall a surface of revolution with spline generatrix
//! radius 3 at z 0, 3.4 at z 2, 3 at z 4) grown by 0.25: itself a solid of revolution whose
//! profile is the meridian profile grown by 0.25, the outer wall the offset of the revolved wall.
use cad_kernel::build::{revolve, Profile, ProfileEdge};
use cad_kernel::nurbs::interpolate;
use cad_kernel::offset::{grown, Join};
use cad_kernel::topo::Brep;
use std::sync::Arc;

pub fn build() -> Result<Brep, String> {
    let generatrix = interpolate(
        &[[3.0, 0.0, 0.0], [3.35, 0.0, 1.0], [3.4, 0.0, 2.0], [3.35, 0.0, 3.0], [3.0, 0.0, 4.0]],
        &[0.0, 1.0, 2.0, 3.0, 4.0],
        3,
    )
    .ok_or("the generatrix was not interpolated")?;
    let profile = Profile {
        origin: [0.0, 0.0, 0.0],
        normal: [0.0, -1.0, 0.0],
        loops: vec![vec![
            ProfileEdge::Line { a: [2.0, 0.0, 0.0], b: [3.0, 0.0, 0.0] },
            ProfileEdge::Spline(Arc::new(generatrix)),
            ProfileEdge::Line { a: [3.0, 0.0, 4.0], b: [2.0, 0.0, 4.0] },
            ProfileEdge::Line { a: [2.0, 0.0, 4.0], b: [2.0, 0.0, 0.0] },
        ]],
        names: vec![],
    };
    let annulus = revolve(&profile, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0], std::f64::consts::TAU)?;
    Ok(grown(&annulus, 0.25, Join::Round)?)
}

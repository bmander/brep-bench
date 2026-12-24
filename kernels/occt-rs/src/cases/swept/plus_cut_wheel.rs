//! A wheel cut by a plus turning in mesh with it: the plus turns by t about z while the wheel
//! turns by −2t/3 about the line through (−50, 0), t from 0 to 540°.
//!
//! Seen from the wheel the plus turns by t about z and then by 2t/3 about the wheel's axis.
//! occt-envelope cuts the plus's swept section from the wheel's disk (the plus spans the wheel
//! along z) and carries the result from z = −8 to z = −2.

use crate::Refusal;
use occt_envelope::{sweep_prism_with, CompoundMotion, Frame, Op, PrismTool, PrismWork, Region};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let tool = PrismTool {
        frame: Frame::new([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
        profile: vec![
            [30.0, -4.0],
            [30.0, 4.0],
            [4.0, 4.0],
            [4.0, 30.0],
            [-4.0, 30.0],
            [-4.0, 4.0],
            [-30.0, 4.0],
            [-30.0, -4.0],
            [-4.0, -4.0],
            [-4.0, -30.0],
            [4.0, -30.0],
            [4.0, -4.0],
        ],
        z0: -10.0,
        z1: 0.0,
    };
    let motion = CompoundMotion::new()
        .turn([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 1.0)
        .turn([-50.0, 0.0, 0.0], [0.0, 0.0, 1.0], 2.0 / 3.0);
    let work = PrismWork { region: Region::Disk { c: [-50.0, 0.0], r: 40.0 }, z0: -8.0, z1: -2.0 };
    Ok(sweep_prism_with(&tool, &motion, 0.0, 540f64.to_radians(), &work, Op::Cut)?)
}

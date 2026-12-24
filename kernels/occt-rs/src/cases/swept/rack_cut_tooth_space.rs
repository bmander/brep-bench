//! A tooth space cut by a rack tooth rolled round a blank: module 2, 20 teeth, 20°.
//!
//! In the plane y = 0, with (x, z) as plane coordinates, the rack slides by −20 along z per
//! radian while turning about the origin, so its pitch line x = 20 rolls on the pitch circle,
//! from −60° to 60°. occt-envelope cuts the swept section from the blank's disk (the tooth spans
//! the blank along y) and carries the result from y = 0 to y = 6.

use crate::Refusal;
use occt_envelope::{sweep_prism_with, CompoundMotion, Frame, Op, PrismTool, PrismWork, Region};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    // plane coordinates (x, z): normal ex × ey = −y, so frame height h is at y = −h
    let frame = Frame::new([0.0; 3], [0.0, -1.0, 0.0], [1.0, 0.0, 0.0]);
    let tool = PrismTool {
        frame,
        profile: vec![[18.0, -0.842856], [24.0, -3.026666], [24.0, 3.026666], [18.0, 0.842856]],
        z0: -8.0,
        z1: 2.0,
    };
    let motion = CompoundMotion::new()
        .slide([0.0, 0.0, -20.0])
        .turn([0.0, 0.0, 0.0], [0.0, -1.0, 0.0], 1.0);
    let work = PrismWork { region: Region::Disk { c: [0.0, 0.0], r: 22.0 }, z0: -6.0, z1: 0.0 };
    let a = 60f64.to_radians();
    Ok(sweep_prism_with(&tool, &motion, -a, a, &work, Op::Cut)?)
}

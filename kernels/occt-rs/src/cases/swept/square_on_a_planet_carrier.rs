//! A square bar carried round on a planet: centre round the circle of radius 5 about z, the bar
//! turning by −2t about its own centre (−3t against the carrier), t over a whole turn.
//!
//! occt-envelope's planar sweep: the section's boundary from the corners' trochoids and the
//! sides' envelopes, trimmed against the exact swept set, carried from z = 0 to z = 2.

use crate::Refusal;
use occt_envelope::{sweep_prism, CompoundMotion, Frame, PrismTool};
use occt_topo::Shape;
use std::f64::consts::PI;

pub fn build() -> Result<Shape, Refusal> {
    let tool = PrismTool {
        frame: Frame::new([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
        profile: vec![[4.0, -1.0], [6.0, -1.0], [6.0, 1.0], [4.0, 1.0]],
        z0: 0.0,
        z1: 2.0,
    };
    let motion = CompoundMotion::new()
        .turn([5.0, 0.0, 0.0], [0.0, 0.0, 1.0], -3.0)
        .turn([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 1.0);
    Ok(sweep_prism(&tool, &motion, 0.0, 2.0 * PI)?)
}

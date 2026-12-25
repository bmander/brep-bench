//! A cube tumbled through space.
//!
//! occt-envelope's polyhedral sweep: each face of a convex polyhedron touches the swept
//! boundary along a segment (where the body's velocity runs in the face's plane), each edge
//! along the stretch where its two faces disagree on that, each vertex where its faces do; the
//! face, edge and vertex sheets are built in closed form between the motion's events, trimmed
//! along their self-crossings against the exact swept set and built as one B-rep.

use crate::Refusal;
use occt_envelope::poly::Polyhedron;
use occt_envelope::{sweep_polyhedron, CompoundMotion};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let cube = Polyhedron::cuboid([2.4, -0.6, 1.4], [3.6, 0.6, 2.6]);
    // turned by t/4 about the vertical line through (2, 0, 0), then by −t about the line through
    // (0, 0.5, 0.5) along x
    let motion = CompoundMotion::new().turn([2.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.25).turn([0.0, 0.5, 0.5], [1.0, 0.0, 0.0], -1.0);
    let a = 75f64.to_radians();
    Ok(sweep_polyhedron(&cube, &motion, -a, a)?)
}

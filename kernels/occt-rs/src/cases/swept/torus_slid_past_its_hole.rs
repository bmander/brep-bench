//! Sweep a ring through at least its diameter by sliding and turning its section.

use crate::helpers::*;
use crate::sweep::{shift, turn, unified, united};
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Circle, Curve, HCurve, HSurface, Plane, Surface};
use occt_gp::{gp, Ax2, Ax3, Dir, Pnt, Vec3, D};
use occt_topo::Shape;
use std::f64::consts::PI;
use std::sync::Arc;

pub fn build() -> Result<Shape, Refusal> {
    let (big, r, length) = (
        param_f64("major", 10.0),
        param_f64("minor", 3.0),
        param_f64("travel", 24.0),
    );
    // Every horizontal annulus has inner diameter <= travel. Its slide
    // fills the gap, giving two semicircles and a straight middle strip.
    let a = Pnt::new(0.0, big, -r);
    let b = Pnt::new(0.0, big, r);
    // The outer half of the section circle, in the plane x = 0, from a through (0, R + r, 0) to b.
    let circle: HCurve = Arc::new(Curve::Circle(Circle::new(
        Ax2::new(Pnt::new(0.0, big, 0.0), Dir::DX, Dir::DY)?,
        r,
    )?));
    let arc = MakeEdge::curve_points(&circle, &a, &b)?.edge()?.clone();
    let p = Pnt::new(0.0, 0.0, r);
    let q = Pnt::new(0.0, 0.0, -r);
    let mut edges = vec![arc];
    for (s, e) in [(b, p), (p, q), (q, a)] {
        edges.push(MakeEdge::from_points(&s, &e)?.edge()?.clone());
    }
    let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    let yz: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_pnt_d_d(
        Pnt::new(0.0, 0.0, 0.0),
        D::X,
        D::Y,
    ))));
    let half = MakeFace::surface_wire(&yz, &wire, true)?.face_result()?.clone();
    let left = revolve(half.as_shape(), gp::OZ, PI)?;
    let right = shift(&turn(&left, gp::OZ, 180.0)?, (length, 0.0, 0.0))?;
    let side = extrude(half.as_shape(), Vec3::new(length, 0.0, 0.0))?;
    let other = turn(&side, gp::OX, 180.0)?;
    Ok(unified(&united(&[left, right, side, other])?))
}

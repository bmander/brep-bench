//! Two crossing pipes. The vertical outside has four rational quadratic spans.

use crate::helpers::*;
use crate::sweep::outward;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{BSplineCurve, Curve, HCurve, HSurface, Plane, Surface};
use occt_gp::{Ax2, Ax3, Dir, Pnt, Vec3, D};
use occt_topo::Shape;
use std::f64::consts::PI;
use std::sync::Arc;

fn outside(angle: f64) -> Result<Shape, Refusal> {
    let xy = [
        (1.0, 0.0),
        (1.0, 1.0),
        (0.0, 1.0),
        (-1.0, 1.0),
        (-1.0, 0.0),
        (-1.0, -1.0),
        (0.0, -1.0),
        (1.0, -1.0),
        (1.0, 0.0),
    ];
    let (s, c) = angle.sin_cos();
    let poles: Vec<Pnt> = xy
        .iter()
        .map(|&(x, y)| Pnt::new(6.0 * (x * c - y * s), 6.0 * (x * s + y * c), -30.0))
        .collect();
    let h = 0.5_f64.sqrt();
    let weights = vec![1.0, h, 1.0, h, 1.0, h, 1.0, h, 1.0];
    let mut curve = BSplineCurve::new_rational(
        poles,
        weights,
        vec![0.0, 1.0, 2.0, 3.0, 4.0],
        vec![3, 2, 2, 2, 3],
        2,
        false,
        true,
    )?;
    // The equal outsides cross at y = 6 and y = -6. An edge of the wall ending just beside
    // either point makes the union lose or double part of a pipe, so the edges end midway
    // between, at 45 degrees and every quarter turn on: the curve is made periodic, the same
    // four spans with no end of its own, for an edge to run across its seam.
    curve.set_periodic();
    let curve: HCurve = Arc::new(Curve::BSpline(curve));
    let ends: Vec<Pnt> = [PI / 4.0, 3.0 * PI / 4.0, 5.0 * PI / 4.0, 7.0 * PI / 4.0]
        .iter()
        .map(|a| Pnt::new(6.0 * a.cos(), 6.0 * a.sin(), -30.0))
        .collect();
    let mut edges = Vec::with_capacity(4);
    for k in 0..4 {
        edges.push(MakeEdge::curve_points(&curve, &ends[k], &ends[(k + 1) % 4])?.edge()?.clone());
    }
    let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    let pl: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_pnt_d_d(
        Pnt::new(0.0, 0.0, -30.0),
        D::Z,
        D::X,
    ))));
    let base = MakeFace::surface_wire(&pl, &wire, true)?.face_result()?.clone();
    outward(&extrude(base.as_shape(), Vec3::new(0.0, 0.0, 60.0))?)
}

pub fn build() -> Result<Shape, Refusal> {
    let angle = param_f64("angle", 37.0).to_radians();
    let (x, z) = (angle.sin(), angle.cos());
    let inclined = |radius: f64, half: f64| -> Result<Shape, Refusal> {
        let axes = Ax2::new(
            Pnt::new(-half * x, 0.0, -half * z),
            Dir::new(x, 0.0, z)?,
            Dir::new(0.0, 1.0, 0.0)?,
        )?;
        cylinder(axes, radius, 2.0 * half)
    };
    let blank = fuse(&outside(param_f64("seam", 0.0).to_radians())?, &inclined(6.0, 30.0)?)?;
    cut(&cut(&blank, &cyl_z((0.0, 0.0, -31.0), 4.0, 62.0)?)?, &inclined(4.0, 31.0)?)
}

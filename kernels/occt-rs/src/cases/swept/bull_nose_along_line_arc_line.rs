//! A bull-nose mill run along a line, an arc and a line.

use crate::helpers::{box_corners, revolve};
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{BSplineCurve, Circle, Curve, HCurve, HSurface, Plane, Surface};
use occt_gp::{Ax1, Ax2, Ax3, Dir, Pnt, D};
use occt_solidsweep::{sweep_cut_general, PathMotion, PathOrientation};
use occt_topo::Shape;
use std::f64::consts::{FRAC_1_SQRT_2, PI};
use std::sync::Arc;

const RADIUS: f64 = 2.0;
const ROUND: f64 = 0.5;
const BOTTOM: f64 = -1.5;
const TOP: f64 = 5.0;

fn mill() -> Result<Shape, Refusal> {
    let flat = RADIUS - ROUND;
    let p0 = Pnt::new(0.0, 0.0, BOTTOM);
    let p1 = Pnt::new(flat, 0.0, BOTTOM);
    let p2 = Pnt::new(RADIUS, 0.0, BOTTOM + ROUND);
    let p3 = Pnt::new(RADIUS, 0.0, TOP);
    let p4 = Pnt::new(0.0, 0.0, TOP);

    let circ_ax = Ax2::from_pnt_d_d(Pnt::new(flat, 0.0, BOTTOM + ROUND), D::NY, D::X);
    let circ: HCurve = Arc::new(Curve::Circle(Circle::new(circ_ax, ROUND)?));
    let e0 = MakeEdge::from_points(&p0, &p1)?.edge()?.clone();
    let e1 = MakeEdge::curve_points_params(&circ, &p1, &p2, 1.5 * PI, 2.0 * PI)?
        .edge()?
        .clone();
    let e2 = MakeEdge::from_points(&p2, &p3)?.edge()?.clone();
    let e3 = MakeEdge::from_points(&p3, &p4)?.edge()?.clone();
    let e4 = MakeEdge::from_points(&p4, &p0)?.edge()?.clone();
    let wire = MakeWire::from_edges(&[e0, e1, e2, e3, e4])?.wire()?.clone();

    let pl: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_pnt_d_d(
        Pnt::new(0.0, 0.0, 0.0),
        D::NY,
        D::X,
    ))));
    let half = MakeFace::surface_wire(&pl, &wire, true)?
        .face_result()?
        .clone();
    revolve(half.as_shape(), Ax1::from_d(D::Z), 2.0 * PI)
}

/// The path: a line to (20, 0), a quarter circle about (20, 10) to (30, 10) and a line to
/// (30, 30), one rational quadratic B-spline (the arc exact), over t in [0, 3].
fn path() -> Result<BSplineCurve, Refusal> {
    let poles = [(0.0, 0.0), (10.0, 0.0), (20.0, 0.0), (30.0, 0.0), (30.0, 10.0), (30.0, 20.0), (30.0, 30.0)]
        .iter()
        .map(|&(x, y)| Pnt::new(x, y, 0.0))
        .collect();
    Ok(BSplineCurve::new_rational(
        poles,
        vec![1.0, 1.0, 1.0, FRAC_1_SQRT_2, 1.0, 1.0, 1.0],
        vec![0.0, 1.0, 2.0, 3.0],
        vec![3, 2, 2, 3],
        2,
        false,
        true,
    )?)
}

pub fn build() -> Result<Shape, Refusal> {
    // The mill's frame follows the path (the arc is a turn), its axis kept on z.
    let up = Dir::new(0.0, 0.0, 1.0)?;
    let motion = PathMotion::new(Arc::new(Curve::BSpline(path()?)), PathOrientation::Follow { up });
    let block = box_corners(Pnt::new(-10.0, -10.0, -10.0), Pnt::new(40.0, 40.0, 0.0))?;
    Ok(sweep_cut_general(&block, &mill()?, &motion, 0.0, 3.0)?)
}

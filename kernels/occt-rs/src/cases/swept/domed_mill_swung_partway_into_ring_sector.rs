//! A domed mill swung partway into a curved block.

use crate::helpers::revolve;
use crate::sweep::{ring_sector, turn};
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Circle, Curve, HCurve, HSurface, Plane, Surface};
use occt_gp::{Ax1, Ax2, Ax3, Pnt, D};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;
use std::f64::consts::PI;
use std::sync::Arc;

const AXIS: f64 = 10.0;
const RADIUS: f64 = 1.0;
const TOP: f64 = 3.0;
const DOME_CENTRE: f64 = 1.2;
const DOME_RADIUS: f64 = 2.0;
const START: f64 = -140.0;
const STOP: f64 = 30.0;

fn mill() -> Result<Shape, Refusal> {
    let low = DOME_CENTRE - DOME_RADIUS;
    let rim = DOME_CENTRE - (DOME_RADIUS * DOME_RADIUS - RADIUS * RADIUS).sqrt();
    let alpha = (RADIUS / DOME_RADIUS).asin();
    let p0 = Pnt::new(AXIS, 0.0, low);
    let p1 = Pnt::new(AXIS + RADIUS, 0.0, rim);
    let p2 = Pnt::new(AXIS + RADIUS, 0.0, TOP);
    let p3 = Pnt::new(AXIS, 0.0, TOP);

    let circ_ax = Ax2::from_pnt_d_d(Pnt::new(AXIS, 0.0, DOME_CENTRE), D::NY, D::X);
    let circ: HCurve = Arc::new(Curve::Circle(Circle::new(circ_ax, DOME_RADIUS)?));
    let e0 = MakeEdge::curve_points_params(&circ, &p0, &p1, 1.5 * PI, 1.5 * PI + alpha)?
        .edge()?
        .clone();
    let e1 = MakeEdge::from_points(&p1, &p2)?.edge()?.clone();
    let e2 = MakeEdge::from_points(&p2, &p3)?.edge()?.clone();
    let e3 = MakeEdge::from_points(&p3, &p0)?.edge()?.clone();
    let wire = MakeWire::from_edges(&[e0, e1, e2, e3])?.wire()?.clone();

    let pl: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_pnt_d_d(
        Pnt::new(AXIS, 0.0, 0.0),
        D::NY,
        D::X,
    ))));
    let half = MakeFace::surface_wire(&pl, &wire, true)?
        .face_result()?
        .clone();
    revolve(
        half.as_shape(),
        Ax1::from_pnt_d(Pnt::new(AXIS, 0.0, 0.0), D::Z),
        2.0 * PI,
    )
}

pub fn build() -> Result<Shape, Refusal> {
    let oz = Ax1::from_d(D::Z);
    let tool = turn(&mill()?, oz, START)?;
    Ok(sweep_cut(
        &ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?,
        &tool,
        &Motion::turn(oz),
        0.0,
        (STOP - START).to_radians(),
    )?)
}

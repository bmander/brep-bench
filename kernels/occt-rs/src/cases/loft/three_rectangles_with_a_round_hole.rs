//! A ruled loft through three holed rectangles: the outside lofted through the rectangles, less
//! the hole lofted through the circles (two cone frustums).

use crate::helpers::{circle_wire, cut};
use crate::Refusal;
use occt_brepbuilder::MakePolygon;
use occt_brepfill::api::ThruSections;
use occt_gp::{Ax2, Pnt, D};
use occt_topo::{Shape, Wire};

/// (z, half-width along x, half-width along y, hole radius)
const SECTIONS: [(f64, f64, f64, f64); 3] = [
    (0.0, 20.0, 20.0, 10.0),
    (12.0, 15.0, 11.0, 5.0),
    (36.0, 22.0, 21.0, 12.0),
];

fn rectangle(z: f64, a: f64, b: f64) -> Result<Wire, Refusal> {
    let pts = [
        Pnt::new(a, -b, z),
        Pnt::new(a, b, z),
        Pnt::new(-a, b, z),
        Pnt::new(-a, -b, z),
    ];
    Ok(MakePolygon::from_points(&pts, true)?.wire()?.clone())
}

fn ruled(wires: &[Wire], what: &str) -> Result<Shape, Refusal> {
    let mut loft = ThruSections::new(true, true, 1e-6);
    for w in wires {
        loft.add_wire(w);
    }
    loft.build()?;
    if !loft.is_done() {
        return Err(format!("ThruSections could not loft the {what}").into());
    }
    Ok(loft.shape().clone())
}

pub fn build() -> Result<Shape, Refusal> {
    let mut outside = Vec::new();
    let mut hole = Vec::new();
    for &(z, a, b, r) in &SECTIONS {
        outside.push(rectangle(z, a, b)?);
        hole.push(circle_wire(Ax2::from_pnt_d(Pnt::new(0.0, 0.0, z), D::Z), r)?);
    }
    cut(&ruled(&outside, "rectangles")?, &ruled(&hole, "circles")?)
}

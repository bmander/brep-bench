use crate::helpers::*;
use crate::Refusal;
use occt_fillet::{MakeFillet, VariableSection};
use occt_geom::GeomCurve;
use occt_gp::Pnt;
use occt_topo::brep::tool as bt;
use occt_topo::Shape;

const INNER: f64 = 2.0;
const OUTER: f64 = 8.0;

pub fn build() -> Result<Shape, Refusal> {
    let origin = Pnt::new(0.0, 0.0, 0.0);
    let shell = cut(&sphere(origin, OUTER)?, &sphere(origin, INNER)?)?;
    let octant = common(&shell, &box_from_origin(OUTER + 1.0, OUTER + 1.0, OUTER + 1.0)?)?;
    let edge = edge_with_midpoint(&octant, |p| p.x().abs() < 1e-9 && p.y().abs() < 1e-9 && p.z() > 0.0)?;
    // The balls: centre λc, radius λ/2, c = (1/2, 1/2, 1/√2). The one centred at height z has radius
    // z/√2 and lies z/√2 from both planes: OCCT's linear radius law along the edge, z/√2 from end to end.
    let (Some(c), first, _) = bt::curve_transformed(&edge)? else {
        return Err(Refusal("edge without a curve".into()));
    };
    let z_first = c.value(first)?.z();
    let (z0, z1) = if z_first < 0.5 * (INNER + OUTER) { (INNER, OUTER) } else { (OUTER, INNER) };
    let mut fillet = MakeFillet::new(octant);
    fillet.add_variable_linear(z0 / 2f64.sqrt(), z1 / 2f64.sqrt(), &edge);
    // The round is the envelope of those balls (a right circular cone of half angle 30° about c), not
    // OCCT's circles square to the edge.
    fillet.set_variable_section(1, VariableSection::Envelope)?;
    fillet.build();
    if !fillet.is_done() {
        return Err(Refusal(format!("MakeFillet could not round the edge: {:?}", fillet.last_error())));
    }
    Ok(fillet.shape()?.clone())
}

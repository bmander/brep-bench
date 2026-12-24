//! A ruled loft between two equal squares, each lower corner joined to the upper corner a quarter
//! turn further round: four hyperbolic-paraboloid walls and two flat ends.

use crate::Refusal;
use occt_brepbuilder::MakePolygon;
use occt_brepfill::api::ThruSections;
use occt_gp::Pnt;
use occt_topo::{Shape, Wire};

const HALF: f64 = 10.0;
const HEIGHT: f64 = 20.0;
/// The lower square's corners in order, counter-clockwise from (+x, −y).
const CORNERS: [(f64, f64); 4] = [(1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0)];
/// Each lower corner is joined to the upper corner this many steps further round.
const STEP: usize = 1;

fn square(z: f64, shift: usize) -> Result<Wire, Refusal> {
    let pts: Vec<Pnt> = (0..CORNERS.len())
        .map(|k| {
            let (x, y) = CORNERS[(k + shift) % CORNERS.len()];
            Pnt::new(HALF * x, HALF * y, z)
        })
        .collect();
    Ok(MakePolygon::from_points(&pts, true)?.wire()?.clone())
}

pub fn build() -> Result<Shape, Refusal> {
    let mut loft = ThruSections::new(true, true, 1e-6);
    // The pairing is the point of the case: keep each wire's start and direction as given.
    loft.check_compatibility(false);
    loft.add_wire(&square(0.0, 0)?);
    loft.add_wire(&square(HEIGHT, STEP)?);
    loft.build()?;
    if !loft.is_done() {
        return Err("ThruSections could not loft the squares".into());
    }
    Ok(loft.shape().clone())
}

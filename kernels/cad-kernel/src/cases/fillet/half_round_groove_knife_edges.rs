//! A block from the origin to (10, 10, 30) grooved along y by the cylinder of radius 5 about the
//! line x = 5, z = 30: the groove takes the whole top and meets each side wall tangentially, two
//! knife edges, each rounded to radius 3.
use crate::sketch::polygon;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::fillet::roll;
use cad_kernel::geom::tolerance;
use cad_kernel::topo::Brep;

const WIDTH: f64 = 10.;
const DEPTH: f64 = 10.;
const HEIGHT: f64 = 30.;
const ROUND: f64 = 3.;

pub fn build() -> Result<Brep, String> {
    // the floor, counter-clockwise from above so it faces up, swept up; its sides named, since a
    // round reads faces of one name as pieces of one face (the caps are `far` and `near`)
    let mut floor = polygon(&[[0., 0., 0.], [WIDTH, 0., 0.], [WIDTH, DEPTH, 0.], [0., DEPTH, 0.]]);
    floor.names = vec![["front", "right", "back", "left"].map(String::from).to_vec()];
    let stock = prism(&floor, 0., HEIGHT)?;
    // the groove's cylinder, its axis along the middle of the top, running past both ends
    let cutter = prism(&disc([WIDTH / 2., -1., HEIGHT], [0., 1., 0.], WIDTH / 2.), 0., DEPTH + 2.)?;
    let mut part = combined(&stock, &cutter, Op::Cut, 0.)?;
    // each knife edge, the top edge of a wall, picked by its middle: the wall and the groove meet
    // tangent there, and the ball rolls in where they stand twice its radius apart
    for x in [0., WIDTH] {
        let round = roll(&part, [x, DEPTH / 2., HEIGHT], ROUND, tolerance(part.size()))?;
        // a convex edge's round takes its piece away
        let op = if round.concave { Op::Union } else { Op::Cut };
        part = combined(&part, &round.piece, op, 0.)?;
    }
    Ok(part)
}

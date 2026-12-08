//! A block from the origin to (10, 10, 30) grooved along y by the cylinder of radius 5 about the
//! line x = 5, z = 30: the groove takes the whole top and meets each side wall tangentially, two
//! knife edges, each rounded to radius 3.
use crate::sketch::{block, rolled};
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::topo::Brep;

const WIDTH: f64 = 10.;
const DEPTH: f64 = 10.;
const HEIGHT: f64 = 30.;
const ROUND: f64 = 3.;

pub fn build() -> Result<Brep, String> {
    // the groove's cylinder, its axis along the middle of the top, running past both ends
    let cutter = prism(&disc([WIDTH / 2., -1., HEIGHT], [0., 1., 0.], WIDTH / 2.), 0., DEPTH + 2.)?;
    let part = combined(&block([0., 0., 0.], [WIDTH, DEPTH, HEIGHT])?, &cutter, Op::Cut, 0.)?;
    // each knife edge, the top edge of a wall, picked by its middle: the wall and the groove meet
    // tangent there, and the ball rolls in where they stand twice its radius apart
    rolled(&part, &[[0., DEPTH / 2., HEIGHT], [WIDTH, DEPTH / 2., HEIGHT]], ROUND)
}

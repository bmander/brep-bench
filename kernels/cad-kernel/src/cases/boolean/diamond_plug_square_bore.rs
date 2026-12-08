//! The box [-2, 2] × [-2, 2] × [0, 1] bored through by the square [-1, 1]², then fused with a plug
//! 1 high on the diamond |x| + |y| ≤ 3/2, which overlaps the stock in four wedges and leaves four
//! triangular openings through it, one in each quadrant.
use crate::sketch::{block, polygon};
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::prism;
use cad_kernel::topo::Brep;

const HEIGHT: f64 = 1.;
const HALF_DIAGONAL: f64 = 1.5;

pub fn build() -> Result<Brep, String> {
    let stock = block([-2., -2., 0.], [2., 2., HEIGHT])?;
    let bore = block([-1., -1., 0.], [1., 1., HEIGHT])?;
    let bored = combined(&stock, &bore, Op::Cut, 0.)?;
    let d = HALF_DIAGONAL;
    let diamond = polygon(&[[d, 0., 0.], [0., d, 0.], [-d, 0., 0.], [0., -d, 0.]]);
    let plug = prism(&diamond, 0., HEIGHT)?;
    Ok(combined(&bored, &plug, Op::Union, 0.)?)
}

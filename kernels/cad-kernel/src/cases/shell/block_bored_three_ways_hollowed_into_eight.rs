//! The cube from (−5, −5, −5) to (5, 5, 5) bored through along the x, y and z axes with radius 2,
//! hollowed to a wall 1.75 thick with no opening: a void in each of its eight corners.
use crate::sketch::block;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::offset::{shelled, Join, Side};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let mut body = block([-5.; 3], [5.; 3])?;
    for along in [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]] {
        let bore = prism(&disc([0.; 3], along, 2.), -6., 6.)?;
        body = combined(&body, &bore, Op::Cut, 0.)?;
    }
    Ok(shelled(&body, &[], 1.75, Side::In, Join::Round)?)
}

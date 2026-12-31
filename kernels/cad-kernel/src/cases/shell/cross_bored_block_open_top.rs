//! The cube from (−5, −5, −5) to (5, 5, 5) bored through along the x and y axes with radius 2,
//! shelled inward to a wall 0.5 thick, open at its top.
use crate::sketch::{block, faces_through};
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::offset::{shelled, Join, Side};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let mut body = block([-5.; 3], [5.; 3])?;
    for along in [[1., 0., 0.], [0., 1., 0.]] {
        let bore = prism(&disc([0.; 3], along, 2.), -6., 6.)?;
        body = combined(&body, &bore, Op::Cut, 0.)?;
    }
    let open = faces_through(&body, &[[4., 4., 5.]])?;
    Ok(shelled(&body, &open, 0.5, Side::In, Join::Round)?)
}

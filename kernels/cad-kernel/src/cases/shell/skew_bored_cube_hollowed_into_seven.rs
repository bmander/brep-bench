//! The cube from (−6, −6, −6) to (6, 6, 6) bored through by three holes of radius 1 that miss one
//! another, hollowed to a wall 1.75 thick with no opening: the moved holes run through one another
//! and out past the moved sides, and leave seven voids.
use crate::sketch::block;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::offset::{shelled, Join, Side};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let mut body = block([-6.; 3], [6.; 3])?;
    for (through, along) in [
        ([0., 2., -2.], [1., 0., 0.]),
        ([-2., 0., 2.], [0., 1., 0.]),
        ([2., -2., 0.], [0., 0., 1.]),
    ] {
        let hole = prism(&disc(through, along, 1.), -7., 7.)?;
        body = combined(&body, &hole, Op::Cut, 0.)?;
    }
    Ok(shelled(&body, &[], 1.75, Side::In, Join::Round)?)
}

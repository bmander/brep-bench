//! The block from the origin to (16, 12, 10) less a sealed room, a tunnel, a pocket, a groove, a notch
//! and a step, hollowed to a wall 1 thick with no opening, every edge of the cavity kept sharp.
use crate::sketch::block;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::offset::{shelled, Join, Side};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let mut body = block([0.; 3], [16., 12., 10.])?;
    // each box, run 1 past the block where it reaches a side
    for (low, high) in [
        ([2., 7., 3.], [5., 10., 6.]),       // the room
        ([-1., 3., 2.], [17., 5., 4.]),      // the tunnel
        ([7., 2., 2.], [9., 6., 11.]),       // the pocket
        ([11., -1., 7.], [13., 13., 11.]),   // the groove
        ([-1., -1., 6.], [3., 4., 11.]),     // the notch
        ([12., 8., -1.], [17., 13., 4.]),    // the step
    ] {
        body = combined(&body, &block(low, high)?, Op::Cut, 0.)?;
    }
    Ok(shelled(&body, &[], 1., Side::In, Join::Sharp)?)
}

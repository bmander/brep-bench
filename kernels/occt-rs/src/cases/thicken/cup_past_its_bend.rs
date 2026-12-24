//! A cup's skin thickened by 3 to its inside, past its bend's radius of 2: MakeOffset's thickening with
//! the arc join. The bend's offset turns inside out and drops out; the floor and the wall, moved, are cut
//! where they cross, and a flat ring closes the top between the wall and its offset.

use crate::helpers::*;
use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    cup_thickened_inside(4.0, 2.0, 10.0, 3.0)
}

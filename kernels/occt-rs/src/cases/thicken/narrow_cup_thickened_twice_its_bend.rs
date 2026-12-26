//! A narrow cup's skin thickened by 4 to its inside, twice its bend's radius of 2: MakeOffset's
//! thickening with the arc join, the bend's inside-out offset dropped, the moved floor and wall cut where
//! they cross.

use crate::helpers::*;
use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    cup_thickened_inside(3.0, 2.0, 10.0, 4.0)
}

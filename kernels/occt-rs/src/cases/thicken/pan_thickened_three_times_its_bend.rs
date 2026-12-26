//! A pan's skin thickened by 3 to its inside, three times its bend's radius of 1: MakeOffset's thickening
//! with the arc join, the bend's inside-out offset dropped, the moved floor and wall cut where they cross.

use crate::helpers::*;
use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    cup_thickened_inside(5.0, 1.0, 8.0, 3.0)
}

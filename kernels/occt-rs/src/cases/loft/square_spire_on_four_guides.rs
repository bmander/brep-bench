//! A solid lofted along four guides, the cubic Bézier with poles (9, 9, 0), (15, 15, 8), (12, 12, 19), (0, 0, 24) and its mirror images in the xz and yz
//! planes: the kernel's loft along guides (each wall the Coons patch between two neighbouring guides and the end
//! sections' sides, which with straight sides is the ruled surface of the horizontal segments between them).

use crate::helpers::*;
use crate::Refusal;
use occt_topo::Shape;

const GUIDE: [[f64; 3]; 4] = [
    [9.0, 9.0, 0.0],
    [15.0, 15.0, 8.0],
    [12.0, 12.0, 19.0],
    [0.0, 0.0, 24.0],
];

pub fn build() -> Result<Shape, Refusal> {
    loft_on_four_mirrored_guides(&GUIDE)
}

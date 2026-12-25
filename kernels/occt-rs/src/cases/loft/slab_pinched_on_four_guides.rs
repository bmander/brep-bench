//! A solid lofted along four guides, the cubic Bézier with poles (12, 3.2, 0), (18, −2.8, 8), (15, 0.2, 19), (3, 12.2, 24) and its mirror images in the xz and yz
//! planes: the kernel's loft along guides (each wall the Coons patch between two neighbouring guides and the end
//! sections' sides, which with straight sides is the ruled surface of the horizontal segments between them).

use crate::helpers::*;
use crate::Refusal;
use occt_topo::Shape;

const GUIDE: [[f64; 3]; 4] = [
    [12.0, 3.2, 0.0],
    [18.0, -2.8, 8.0],
    [15.0, 0.2, 19.0],
    [3.0, 12.2, 24.0],
];

pub fn build() -> Result<Shape, Refusal> {
    loft_on_four_mirrored_guides(&GUIDE)
}

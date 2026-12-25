//! An oblique torus tumble through a full turn. See `crate::tumble`.

use crate::Refusal;
use occt_topo::Shape;

// 0.7071 is the case's own number, not 1/√2
#[allow(clippy::approx_constant)]
pub fn build() -> Result<Shape, Refusal> {
    crate::tumble::tumble([3.0, 0.0, 2.0], 0.16, 30.0, 20.0, 0.7071, 0.375, -1.0, -180.0, 180.0)
}

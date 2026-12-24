//! A thin torus tumbled through space. See `crate::tumble`.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    crate::tumble::tumble([3.0, 0.0, 2.0], 0.015, 45.0, 0.0, 0.5f64.sqrt(), 0.25, -1.0, -75.0, 75.0)
}

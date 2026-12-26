//! A thicker torus under the nearly perpendicular tumble. See `crate::tumble`.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    crate::tumble::tumble([2.02, 0.0, 1.0], 0.16, 1.0, 89.0, 0.0, 1.01, -1.0, -180.0, 180.0)
}

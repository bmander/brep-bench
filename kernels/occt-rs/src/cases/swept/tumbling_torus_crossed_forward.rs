//! The forward member of a crossed pair of torus sweeps. See `crate::tumble`.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    crate::tumble::tumble([3.0, 0.0, 2.0], 0.22, 45.0, 20.0, 0.7071, 0.7, -1.0, -100.0, 100.0)
}

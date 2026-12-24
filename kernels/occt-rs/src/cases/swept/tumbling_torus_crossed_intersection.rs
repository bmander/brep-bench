//! Continuous torus tumble: crossed intersection. See `crate::tumble::crossed`.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    crate::tumble::crossed(crate::tumble::Crossed::Intersection)
}

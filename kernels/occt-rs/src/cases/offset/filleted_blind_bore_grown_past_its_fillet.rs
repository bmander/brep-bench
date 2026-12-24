//! A block with a blind bore, the bore's floor filleted, grown by more than the fillet's radius: the
//! general offset engine in its complete intersection mode, which drops the fillet turned inside out
//! and lets the moved bore side and floor meet.

use crate::helpers::*;
use crate::Refusal;
use occt_topo::Shape;
use MeridianSeg::{Arc, Line};

const GROW: f64 = 3.0;

pub fn build() -> Result<Shape, Refusal> {
    // block r 10, z 0..8; bore r 5 down to z 2; its floor edge filleted to 2 (tube about r 3, z 4)
    let block = revolve_meridian(
        &[
            Line((0.0, 0.0), (10.0, 0.0)),
            Line((10.0, 0.0), (10.0, 8.0)),
            Line((10.0, 8.0), (5.0, 8.0)),
            Line((5.0, 8.0), (5.0, 4.0)),
            Arc {
                center: (3.0, 4.0),
                radius: 2.0,
                start: (5.0, 4.0),
                end: (3.0, 2.0),
                ccw: false,
            },
            Line((3.0, 2.0), (0.0, 2.0)),
            Line((0.0, 2.0), (0.0, 0.0)),
        ],
        std::f64::consts::TAU,
    )?;
    offset_complete_by_arc(&block, GROW)
}

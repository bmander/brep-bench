//! A post on a plate, its foot filleted, grown by more than the fillet's radius: the general offset
//! engine in its complete intersection mode, which drops the fillet turned inside out and lets the
//! moved post side and plate top meet.

use crate::helpers::*;
use crate::Refusal;
use occt_topo::Shape;
use MeridianSeg::{Arc, Line};

const GROW: f64 = 3.0;

pub fn build() -> Result<Shape, Refusal> {
    // plate r 8, z −4..0; post r 3, z 0..8; the foot filleted to 2 (tube about r 5, z 2)
    let puck = revolve_meridian(
        &[
            Line((0.0, -4.0), (8.0, -4.0)),
            Line((8.0, -4.0), (8.0, 0.0)),
            Line((8.0, 0.0), (5.0, 0.0)),
            Arc {
                center: (5.0, 2.0),
                radius: 2.0,
                start: (5.0, 0.0),
                end: (3.0, 2.0),
                ccw: false,
            },
            Line((3.0, 2.0), (3.0, 8.0)),
            Line((3.0, 8.0), (0.0, 8.0)),
            Line((0.0, 8.0), (0.0, -4.0)),
        ],
        std::f64::consts::TAU,
    )?;
    offset_complete_by_arc(&puck, GROW)
}

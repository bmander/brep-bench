//! A puck with both rims rounded, shrunk by exactly the rounds' radius: the general offset engine in
//! its complete intersection mode. Each round's tube shrinks onto its center circle and drops out; the
//! moved side and the moved top and bottom share that circle as their edge.

use crate::helpers::*;
use crate::Refusal;
use occt_topo::Shape;
use MeridianSeg::{Arc, Line};

const SHRINK: f64 = 2.0;

pub fn build() -> Result<Shape, Refusal> {
    // the cylinder r 6, z 0..10, both rims rounded to 2 (tubes about r 4 at z 2 and z 8)
    let puck = revolve_meridian(
        &[
            Line((0.0, 0.0), (4.0, 0.0)),
            Arc {
                center: (4.0, 2.0),
                radius: 2.0,
                start: (4.0, 0.0),
                end: (6.0, 2.0),
                ccw: true,
            },
            Line((6.0, 2.0), (6.0, 8.0)),
            Arc {
                center: (4.0, 8.0),
                radius: 2.0,
                start: (6.0, 8.0),
                end: (4.0, 10.0),
                ccw: true,
            },
            Line((4.0, 10.0), (0.0, 10.0)),
            Line((0.0, 10.0), (0.0, 0.0)),
        ],
        std::f64::consts::TAU,
    )?;
    offset_complete_by_arc(&puck, -SHRINK)
}

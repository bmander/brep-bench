//! A block with every edge rounded, slid aslant.

use crate::helpers::box_corners;
use crate::Refusal;
use occt_gp::{Pnt, Vec3};
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_solidsweep::{sweep_solid, Motion};
use occt_topo::Shape;

const ROUND: f64 = 1.0;
const SLIDE: (f64, f64, f64) = (8.0, 5.0, 3.0);

pub fn build() -> Result<Shape, Refusal> {
    // the rounded block: everything within 1 of the box from (1, 1, 1) to (9, 5, 3)
    let core = box_corners(Pnt::new(1.0, 1.0, 1.0), Pnt::new(9.0, 5.0, 3.0))?;
    let mut grown = MakeOffsetShape::new();
    grown.perform_by_join(
        &core,
        ROUND,
        1e-7,
        OffsetMode::Skin,
        false,
        false,
        JoinType::Arc,
        false,
    );
    if !grown.is_done() {
        return Err(Refusal("MakeOffsetShape could not round the block".into()));
    }
    let block = grown.shape().clone();
    let slide = Motion::slide(Vec3::new(SLIDE.0, SLIDE.1, SLIDE.2));
    Ok(sweep_solid(&block, &slide, 0.0, 1.0)?)
}

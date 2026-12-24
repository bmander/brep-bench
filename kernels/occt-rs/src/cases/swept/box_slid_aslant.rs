use crate::helpers::box_corners;
use crate::Refusal;
use occt_gp::{Pnt, Vec3};
use occt_solidsweep::{sweep_solid, Motion};
use occt_topo::Shape;

const CORNER: (f64, f64, f64) = (0.0, 0.0, 0.0);
const FAR_CORNER: (f64, f64, f64) = (10.0, 6.0, 4.0);
const SLIDE: (f64, f64, f64) = (8.0, 5.0, 3.0);

pub fn build() -> Result<Shape, Refusal> {
    let start = box_corners(
        Pnt::new(CORNER.0, CORNER.1, CORNER.2),
        Pnt::new(FAR_CORNER.0, FAR_CORNER.1, FAR_CORNER.2),
    )?;
    let motion = Motion::slide(Vec3::new(SLIDE.0, SLIDE.1, SLIDE.2));
    Ok(sweep_solid(&start, &motion, 0.0, 1.0)?)
}

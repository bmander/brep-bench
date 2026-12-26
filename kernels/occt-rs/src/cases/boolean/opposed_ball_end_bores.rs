use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax2, Dir, Pnt};
use occt_prim::api::MakeOneAxis;
use occt_topo::Shape;
use std::f64::consts::PI;

pub fn build() -> Result<Shape, Refusal> {
    let gap = 8.0 + (1.0 - 2.0 * param_f64("connected", 1.0)) * param_f64("step", 0.01);
    let mut block = box_corners(Pnt::new(-20.0, -15.0, -15.0), Pnt::new(20.0, 15.0, 15.0))?;
    for sign in [1.0, -1.0] {
        // Point the seam away from the small, oblique lens of intersection.
        let axes = Ax2::new(
            Pnt::new(-3.0 * sign, 0.0, gap * sign / 2.0),
            Dir::new(0.0, 0.0, sign)?,
            Dir::new(0.0, 1.0, 0.0)?,
        )?;
        let tip = MakeOneAxis::sphere_axes_lat(axes, 5.0, -PI / 2.0, 0.0, None)?
            .solid()?
            .into_shape();
        let shank = cylinder(axes, 5.0, 16.0)?;
        block = cut(&block, &fuse(&tip, &shank)?)?;
    }
    Ok(block)
}

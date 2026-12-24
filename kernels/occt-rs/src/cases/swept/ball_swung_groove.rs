use crate::helpers::box_corners;
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt, D};
use occt_prim::api::MakeOneAxis;
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;

const BALL_RADIUS: f64 = 3.0;
const SWING_RADIUS: f64 = 12.0;
const SWING_DEG: f64 = 90.0;

pub fn build() -> Result<Shape, Refusal> {
    let start = Pnt::new(SWING_RADIUS, 0.0, 0.0);
    // Ball poles on the y axis so its equator lies in y = 0.
    let ball = MakeOneAxis::sphere_axes(Ax2::from_pnt_d(start, D::Y), BALL_RADIUS)
        .solid()?
        .into_shape();
    let block = box_corners(Pnt::new(-6.0, -6.0, -8.0), Pnt::new(18.0, 18.0, 0.0))?;
    Ok(sweep_cut(
        &block,
        &ball,
        &Motion::turn(gp::OZ),
        0.0,
        (SWING_DEG).to_radians(),
    )?)
}

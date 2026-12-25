use crate::helpers::{cylinder_z, face_through, fuse, polygon_face, revol_up_to};
use crate::Refusal;
use occt_gp::{gp, Ax2, Dir, Pnt};
use occt_prim::api::MakeOneAxis;
use occt_topo::Shape;

const HUB_RADIUS: f64 = 10.0;
const HUB_HEIGHT: f64 = 10.0;
const STOP_RADIUS: f64 = 25.0;
const STOP_FROM: f64 = 120.0;
const STOP_TO: f64 = 135.0;

pub fn build() -> Result<Shape, Refusal> {
    let hub = cylinder_z(HUB_RADIUS, HUB_HEIGHT)?;
    let from_rad = STOP_FROM.to_radians();
    let stop_ax = Ax2::new(
        Pnt::new(0.0, 0.0, 0.0),
        gp::DZ,
        Dir::new(from_rad.cos(), from_rad.sin(), 0.0)?,
    )?;
    let stop = MakeOneAxis::cylinder_axes_angle(
        stop_ax,
        STOP_RADIUS,
        HUB_HEIGHT,
        (STOP_TO - STOP_FROM).to_radians(),
    )?
    .solid()?
    .into_shape();
    let base = fuse(&hub, &stop)?;

    let rib_profile = polygon_face(&[
        Pnt::new(5.0, 0.0, 0.0),
        Pnt::new(20.0, 0.0, 0.0),
        Pnt::new(20.0, 0.0, 4.0),
        Pnt::new(5.0, 0.0, 4.0),
    ])?;
    // The stop's face in the half-plane at 120°, through a point of it between the hub and the stop's rim.
    let r = 0.5 * (HUB_RADIUS + STOP_RADIUS);
    let stop_face = face_through(&base, Pnt::new(r * from_rad.cos(), r * from_rad.sin(), 0.5 * HUB_HEIGHT))?;
    // BRepFeat_MakeRevol: the rib turned about the z axis until it meets that face, fused with the base.
    revol_up_to(&base, &rib_profile, None, gp::OZ, true, stop_face.as_shape())
}

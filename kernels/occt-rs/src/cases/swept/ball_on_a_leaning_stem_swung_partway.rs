//! A ball on a leaning stem swung partway into a ring sector.

use crate::helpers::{cylinder, fuse, polygon_face, revolve, sphere};
use crate::Refusal;
use occt_gp::{Ax1, Ax2, Dir, Pnt};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let lean = 20f64.to_radians();
    let center = Pnt::new(10.0, 0.0, 0.0);
    let ball = sphere(center, 0.8)?;
    let stem = cylinder(
        Ax2::from_pnt_dir(center, Dir::new(0.0, lean.sin(), lean.cos())?),
        0.4,
        3.0,
    )?;
    let tool = fuse(&ball, &stem)?;
    let z = Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::new(0.0, 0.0, 1.0)?);
    let section = polygon_face(&[
        Pnt::new(8.0, 0.0, -1.0),
        Pnt::new(12.0, 0.0, -1.0),
        Pnt::new(12.0, 0.0, 1.0),
        Pnt::new(8.0, 0.0, 1.0),
    ])?;
    let block = revolve(section.as_shape(), z, 60f64.to_radians())?;
    Ok(sweep_cut(
        &block,
        &tool,
        &Motion::turn(z),
        (-140f64).to_radians(),
        30f64.to_radians(),
    )?)
}

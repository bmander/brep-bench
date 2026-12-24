//! A curved block grooved by a leaning torus turned past it.

use crate::helpers::torus;
use crate::Refusal;
use occt_gp::{Ax1, Ax2, Dir, Pnt};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let block = super::drum_leaning_to_a_screw::ring_sector()?;
    let (s, c) = 25f64.to_radians().sin_cos();
    let cutter = torus(
        Ax2::new(
            Pnt::new(5.0, 0.0, 0.0),
            Dir::new(0.0, s, c)?,
            Dir::new(1.0, 0.0, 0.0)?,
        )?,
        2.5,
        2.0,
    )?;
    let axis = Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::new(0.0, 0.0, 1.0)?);
    Ok(sweep_cut(
        &block,
        &cutter,
        &Motion::turn(axis),
        (-140f64).to_radians(),
        140f64.to_radians(),
    )?)
}

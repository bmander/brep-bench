//! A ball on an arm, turned half a turn as its axis slides.
//!
//! The motion is no screw (the slide is square to the turn's axis): it rolls, and its twist
//! changes as it runs, so it takes occt-solidsweep's general route.

use crate::helpers::sphere;
use crate::Refusal;
use occt_gp::{Ax1, Dir, Pnt, Vec3};
use occt_solidsweep::{sweep_solid_general, Composed, Steady};
use occt_topo::Shape;
use std::f64::consts::PI;

pub fn build() -> Result<Shape, Refusal> {
    let ball = sphere(Pnt::new(5.0, 0.0, 0.0), 1.0)?;
    let z = Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::new(0.0, 0.0, 1.0)?);
    // turned by 180°·t about z, then slid by (25t, 0, 0)
    let motion = Composed::new().then(Steady::Turn { axis: z }, PI).then(
        Steady::Slide {
            direction: Vec3::new(25.0, 0.0, 0.0),
        },
        1.0,
    );
    Ok(sweep_solid_general(&ball, &motion, 0.0, 1.0)?)
}

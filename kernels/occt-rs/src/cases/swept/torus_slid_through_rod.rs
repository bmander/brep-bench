use crate::helpers::{cylinder_z, torus};
use crate::Refusal;
use occt_gp::{Ax2, Pnt, Vec3, D};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;

const ROD_RADIUS: f64 = 5.0;
const ROD_LENGTH: f64 = 20.0;
const WHEEL_START: (f64, f64, f64) = (11.5, 0.0, -9.0);
const WHEEL_END: (f64, f64, f64) = (11.5, 0.0, 29.0);
const WHEEL_RADIUS: f64 = 6.0;
const TUBE_RADIUS: f64 = 2.0;

pub fn build() -> Result<Shape, Refusal> {
    let centre = Pnt::new(WHEEL_START.0, WHEEL_START.1, WHEEL_START.2);
    let end_centre = Pnt::new(WHEEL_END.0, WHEEL_END.1, WHEEL_END.2);
    let wheel = torus(Ax2::from_pnt_d(centre, D::Y), WHEEL_RADIUS, TUBE_RADIUS)?;
    let rod = cylinder_z(ROD_RADIUS, ROD_LENGTH)?;
    let slide = Motion::slide(Vec3::from_points(&centre, &end_centre));
    Ok(sweep_cut(&rod, &wheel, &slide, 0.0, 1.0)?)
}

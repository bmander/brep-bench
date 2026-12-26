//! A V groove cut by a sharp V wheel slid across a block.

use crate::helpers::{box_corners, polygon_face, revolve};
use crate::sweep::slid;
use crate::Refusal;
use occt_gp::{Ax1, Pnt, Vec3, D};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;
use std::f64::consts::PI;

const CENTRE: (f64, f64, f64) = (-8.0, 0.0, 14.0);
const SLIDE: (f64, f64, f64) = (36.0, 0.0, 0.0);

pub fn build() -> Result<Shape, Refusal> {
    let x = CENTRE.0;
    let half_w = 3.0 * 30.0_f64.to_radians().tan();
    let corners = [
        Pnt::new(x, 0.0, 8.0),
        Pnt::new(x, -half_w, 11.0),
        Pnt::new(x, half_w, 11.0),
    ];
    let triangle = polygon_face(&corners)?;
    let wheel = revolve(
        triangle.as_shape(),
        Ax1::from_pnt_d(Pnt::new(CENTRE.0, CENTRE.1, CENTRE.2), D::Y),
        2.0 * PI,
    )?;
    let block = box_corners(Pnt::new(0.0, -5.0, 0.0), Pnt::new(20.0, 5.0, 10.0))?;
    Ok(sweep_cut(
        &block,
        &wheel,
        &Motion::slide(Vec3::new(SLIDE.0, SLIDE.1, SLIDE.2)),
        0.0,
        1.0,
    )?)
}

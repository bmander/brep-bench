//! An ellipsoid pushed aslant wholly through a plate.

use crate::helpers::box_corners;
use crate::Refusal;
use occt_brepbuilder::{MakeFace, MakeSolid};
use occt_brepbuilder2::brep_lib::orient_closed_solid;
use occt_geom::{BSplineSurface, HSurface, Surface};
use occt_gp::{Pnt, Vec3};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::{Builder, Shape};
use std::f64::consts::FRAC_1_SQRT_2 as H;
use std::sync::Arc;

const CENTRE: (f64, f64, f64) = (-2.0, -1.5, -4.0);
const SEMI: (f64, f64, f64) = (3.0, 2.0, 1.5);
const PUSH: (f64, f64, f64) = (4.0, 3.0, 12.0);

const CIRCLE: [(f64, f64); 9] = [
    (1.0, 0.0),
    (1.0, 1.0),
    (0.0, 1.0),
    (-1.0, 1.0),
    (-1.0, 0.0),
    (-1.0, -1.0),
    (0.0, -1.0),
    (1.0, -1.0),
    (1.0, 0.0),
];
const CIRCLE_W: [f64; 9] = [1.0, H, 1.0, H, 1.0, H, 1.0, H, 1.0];
const MERIDIAN: [(f64, f64); 5] = [(0.0, -1.0), (1.0, -1.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
const MERIDIAN_W: [f64; 5] = [1.0, H, 1.0, H, 1.0];

/// The ellipsoid, exactly, as the stretched rational form of the unit sphere.
fn ellipsoid() -> Result<Shape, Refusal> {
    let mut poles = Vec::with_capacity(CIRCLE.len() * MERIDIAN.len());
    let mut weights = Vec::with_capacity(CIRCLE.len() * MERIDIAN.len());
    for (&(cx, cy), &wi) in CIRCLE.iter().zip(CIRCLE_W.iter()) {
        for (&(rho, z), &wj) in MERIDIAN.iter().zip(MERIDIAN_W.iter()) {
            poles.push(Pnt::new(
                CENTRE.0 + SEMI.0 * rho * cx,
                CENTRE.1 + SEMI.1 * rho * cy,
                CENTRE.2 + SEMI.2 * z,
            ));
            weights.push(wi * wj);
        }
    }
    let surf: HSurface = Arc::new(Surface::BSpline(BSplineSurface::new_rational(
        &poles,
        &weights,
        MERIDIAN.len(),
        &[0.0, 0.25, 0.5, 0.75, 1.0],
        &[0.0, 0.5, 1.0],
        &[3, 2, 2, 2, 3],
        &[3, 2, 3],
        2,
        2,
        false,
        false,
    )?));
    let face = MakeFace::surface(&surf, 1e-9)?.face_result()?.clone();
    let shell = Builder.make_shell();
    Builder.add(shell.as_shape(), face.as_shape())?;
    shell.set_closed(true);
    let mut solid = MakeSolid::from_shells(&[shell])?.solid().clone();
    orient_closed_solid(&mut solid)?;
    Ok(solid.into_shape())
}

pub fn build() -> Result<Shape, Refusal> {
    let plate = box_corners(Pnt::new(-15.0, -15.0, 0.0), Pnt::new(15.0, 15.0, 4.0))?;
    let push = Motion::slide(Vec3::new(PUSH.0, PUSH.1, PUSH.2));
    Ok(sweep_cut(&plate, &ellipsoid()?, &push, 0.0, 1.0)?)
}

//! The oloid: the convex hull of two circles of radius 10 in perpendicular planes, each through the
//! other's centre (one in the xy plane about the origin, one in the xz plane about (10, 0, 0)).
//!
//! Its surface is the developable surface between the circles: each ruling joins a point of one to
//! a point of the other where one plane touches both. OCCT-Rust's developable_surface traces those
//! rulings (occt_brepfill::developable). In the quarter y ≥ 0, z ≥ 0 they run from the ruling in the
//! plane z = 0, from the first circle at 60° to the second at its far point (20, 0, 0), to the one
//! in the plane y = 0, from (−10, 0, 0) to the second circle at 120°. The other three quarters are
//! its mirror images in the planes z = 0 and y = 0, and the four are sewn into the solid, whose
//! only folds are the circles' outer 240° arcs.

use crate::Refusal;
use occt_brepbuilder::{MakeFace, MakeSolid};
use occt_brepbuilder2::brep_lib::orient_closed_solid;
use occt_brepbuilder2::modifier::Transform;
use occt_brepfill::developable::developable_surface;
use occt_geom::{Circle, Curve, Surface};
use occt_gp::{Ax2, Dir, Pnt, Trsf};
use occt_sewing::Sewing;
use occt_topo::{Explorer, Shape, ShapeEnum, Shell};
use std::f64::consts::PI;
use std::sync::Arc;

const R: f64 = 10.0;

fn mirrored(s: &Shape, normal: Dir) -> Result<Shape, Refusal> {
    let t = Trsf::mirror_ax2(&Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, 0.0), normal));
    Ok(Transform::new(s, &t, true)?.shape()?.clone())
}

pub fn build() -> Result<Shape, Refusal> {
    // The first circle: (R cos t, R sin t, 0). The second: (R + R cos s, 0, R sin s).
    let a = Arc::new(Curve::Circle(Circle::new(
        Ax2::new(Pnt::new(0.0, 0.0, 0.0), Dir::DZ, Dir::DX)?,
        R,
    )?));
    let b = Arc::new(Curve::Circle(Circle::new(
        Ax2::new(Pnt::new(R, 0.0, 0.0), Dir::new(0.0, -1.0, 0.0)?, Dir::DX)?,
        R,
    )?));
    let quarter = developable_surface(&a, &b, (PI / 3.0, 0.0), (PI, 2.0 * PI / 3.0), 1e-9 * R)?;
    let face = MakeFace::surface(&Arc::new(Surface::BSpline(quarter)), 1e-9)?
        .face_result()?
        .clone();
    let upper = face.as_shape().clone();
    let lower = mirrored(&upper, Dir::DZ)?;
    let mut sewing = Sewing::new(1e-7, true, true, true, false);
    for f in [upper, lower] {
        sewing.add(&f)?;
        sewing.add(&mirrored(&f, Dir::new(0.0, 1.0, 0.0)?)?)?;
    }
    sewing.perform()?;
    let ex = Explorer::find(sewing.sewed_shape(), ShapeEnum::Shell);
    if !ex.more() {
        return Err("the four quarters of the oloid sewed into no shell".into());
    }
    let shell = Shell::from_shape_unchecked(ex.current().clone());
    let mut solid = MakeSolid::from_shells(&[shell])?.solid().clone();
    orient_closed_solid(&mut solid)?;
    Ok(solid.into_shape())
}

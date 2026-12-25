//! A groove cut by a bar drafted both ways from a parting line.

use crate::helpers::polygon_face;
use crate::sweep::{found, outward, ring_sector, turn};
use crate::Refusal;
use occt_brepbuilder::MakeSolid;
use occt_brepbuilder2::brep_lib::orient_closed_solid;
use occt_gp::{Ax1, Pnt, D};
use occt_sewing::Sewing;
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::{Shape, ShapeEnum, Shell};

const INNER: f64 = 10.0;
const OUTER: f64 = 13.0;
const HALF_WIDTH: f64 = 2.0;
const HALF_HEIGHT: f64 = 4.0;
const START: f64 = -140.0;
const STOP: f64 = 140.0;

fn point(a: f64, b: f64, h: f64) -> Pnt {
    let tilt = 20.0_f64.to_radians();
    let (s, c) = tilt.sin_cos();
    Pnt::new(a, b * c + h * s, -b * s + h * c)
}

fn bar() -> Result<Shape, Refusal> {
    let draft = 2.0_f64.to_radians().tan();
    let corners = |h: f64| -> [Pnt; 4] {
        let shrink = h.abs() * draft;
        [
            point(INNER + shrink, -HALF_WIDTH + shrink, h),
            point(OUTER - shrink, -HALF_WIDTH + shrink, h),
            point(OUTER - shrink, HALF_WIDTH - shrink, h),
            point(INNER + shrink, HALF_WIDTH - shrink, h),
        ]
    };
    let low = corners(-HALF_HEIGHT);
    let middle = corners(0.0);
    let high = corners(HALF_HEIGHT);

    let mut loops: Vec<[Pnt; 4]> = vec![low, high];
    for i in 0..4 {
        let j = (i + 1) % 4;
        loops.push([low[i], low[j], middle[j], middle[i]]);
        loops.push([middle[i], middle[j], high[j], high[i]]);
    }

    let mut sewing = Sewing::new(1e-7, true, true, true, false);
    for lp in &loops {
        let f = polygon_face(lp)?;
        sewing.add(f.as_shape())?;
    }
    sewing.perform()?;
    let shells = found(sewing.sewed_shape(), ShapeEnum::Shell);
    if shells.is_empty() {
        return Err("MakeSolid declined the bar's sewn faces".into());
    }
    let sh = Shell::from_shape_unchecked(shells[0].clone());
    let mut solid = MakeSolid::from_shells(&[sh])?.solid().clone();
    let _ = orient_closed_solid(&mut solid);
    outward(solid.as_shape())
}

pub fn build() -> Result<Shape, Refusal> {
    let oz = Ax1::from_d(D::Z);
    let tool = turn(&bar()?, oz, START)?;
    Ok(sweep_cut(
        &ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?,
        &tool,
        &Motion::turn(oz),
        0.0,
        (STOP - START).to_radians(),
    )?)
}

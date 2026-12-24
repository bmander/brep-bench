//! A regular tetrahedron carried along a screw.

use crate::helpers::polygon_face;
use crate::sweep::{found, outward};
use crate::Refusal;
use occt_brepbuilder::MakeSolid;
use occt_brepbuilder2::brep_lib::orient_closed_solid;
use occt_gp::{gp, Pnt};
use occt_sewing::Sewing;
use occt_solidsweep::{sweep_solid, Motion};
use occt_topo::{Shape, ShapeEnum, Shell};

const CORNERS: [(f64, f64, f64); 4] = [
    (5.0, 1.0, 1.0),
    (5.0, -1.0, -1.0),
    (3.0, 1.0, -1.0),
    (3.0, -1.0, 1.0),
];
const LEAD: f64 = 5.0;
const START: f64 = 0.0;
const STOP: f64 = 540.0;

fn tetrahedron() -> Result<Shape, Refusal> {
    let mut sewing = Sewing::new(1e-7, true, true, true, false);
    for i in 0..4 {
        let pts: Vec<Pnt> = CORNERS
            .iter()
            .enumerate()
            .filter(|&(j, _)| j != i)
            .map(|(_, &(x, y, z))| Pnt::new(x, y, z))
            .collect();
        let face = polygon_face(&pts)?;
        sewing.add(face.as_shape())?;
    }
    sewing.perform()?;
    let shells = found(sewing.sewed_shape(), ShapeEnum::Shell);
    if shells.is_empty() {
        return Err(Refusal(
            "Sewing produced no shell for the tetrahedron".into(),
        ));
    }
    let sh = Shell::from_shape_unchecked(shells[0].clone());
    let mut solid = MakeSolid::from_shells(&[sh])?.solid().clone();
    let _ = orient_closed_solid(&mut solid);
    outward(solid.as_shape())
}

pub fn build() -> Result<Shape, Refusal> {
    let tool = tetrahedron()?;
    Ok(sweep_solid(
        &tool,
        &Motion::screw(gp::OZ, LEAD),
        0.0,
        (STOP - START).to_radians(),
    )?)
}

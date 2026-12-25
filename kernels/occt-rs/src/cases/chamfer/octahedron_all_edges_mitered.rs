use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeSolid;
use occt_fillet::MakeChamfer;
use occt_gp::Pnt;
use occt_sewing::Sewing;
use occt_topo::{Explorer, Shape, ShapeEnum, Shell};

const SIZE: f64 = 10.0;
const CHAMFER: f64 = SIZE - 2.0;
/// The chamfer distance across a face, square to the edge: the plane x + y = CHAMFER meets the
/// face x + y + z = SIZE in the line z = SIZE − CHAMFER, (SIZE − CHAMFER)·√(3/2) from the edge.
const DISTANCE: f64 = 2.449_489_742_783_178;

fn octahedron() -> Result<Shape, Refusal> {
    let mut sewing = Sewing::new(1e-6, true, true, true, false);
    for &sx in &[1.0_f64, -1.0] {
        for &sy in &[1.0_f64, -1.0] {
            for &sz in &[1.0_f64, -1.0] {
                let pts = [
                    Pnt::new(sx * SIZE, 0.0, 0.0),
                    Pnt::new(0.0, sy * SIZE, 0.0),
                    Pnt::new(0.0, 0.0, sz * SIZE),
                ];
                sewing.add(polygon_face(&pts)?.as_shape())?;
            }
        }
    }
    sewing.perform()?;
    let sewed = sewing.sewed_shape().clone();
    let shell = if sewed.shape_type() == ShapeEnum::Shell {
        Shell::from_shape_unchecked(sewed)
    } else {
        let ex = Explorer::find(&sewed, ShapeEnum::Shell);
        if !ex.more() {
            return Err("Sewing produced no shell for octahedron".into());
        }
        Shell::from_shape_unchecked(ex.current().clone())
    };
    let ms = MakeSolid::from_shells(&[shell])?;
    let mut solid = ms.solid().clone();
    let _ = occt_brepbuilder2::brep_lib::orient_closed_solid(&mut solid);
    Ok(solid.into_shape())
}

pub fn build() -> Result<Shape, Refusal> {
    let solid = octahedron()?;
    // Mitred, the four chamfers at each corner meet in a point, such as (8, 0, 0).
    let mut chamfer = MakeChamfer::new(solid.clone());
    chamfer.set_mitre(true);
    for e in all_edges(&solid) {
        chamfer.add_sym(DISTANCE, &e);
    }
    chamfer.build();
    if !chamfer.is_done() {
        return Err(format!(
            "MakeChamfer could not mitre the octahedron: {:?}",
            chamfer.last_error()
        )
        .into());
    }
    Ok(chamfer.shape()?.clone())
}

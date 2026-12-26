//! Partition a box simultaneously by a bilinear saddle and its tangent plane.

use crate::helpers::*;
use crate::sweep::{compound, found, plane};
use crate::Refusal;
use occt_bop::SplitterApi;
use occt_brepbuilder::MakeFace;
use occt_brepbuilder2::modifier::Copy;
use occt_geom::{BezierSurface, HSurface, Surface};
use occt_gp::Pnt;
use occt_topo::{Shape, ShapeEnum};
use std::sync::Arc;

pub fn build() -> Result<Shape, Refusal> {
    let mut poles = Vec::with_capacity(4);
    for x in [-2.0, 2.0] {
        for y in [-2.0, 2.0] {
            poles.push(Pnt::new(x, y, x * y));
        }
    }
    let surf: HSurface = Arc::new(Surface::Bezier(BezierSurface::new(&poles, 2)?));
    let saddle = MakeFace::surface(&surf, 1e-8)?.face_result()?.clone();
    let block = box_corners(Pnt::new(-1.0, -1.0, -2.0), Pnt::new(1.0, 1.0, 2.0))?;
    let mut splitter = SplitterApi::new();
    splitter.set_arguments(vec![block]);
    splitter.set_tools(vec![saddle.into_shape(), plane((0.0, 0.0, 0.0), (0.0, 0.0, 1.0))?]);
    splitter.build();
    if !splitter.is_done() {
        return Err("the splitter could not partition the block with the two sheets".into());
    }
    // Each cell owns its two-sided interfaces independently in the STEP file.
    let mut cells = Vec::new();
    for s in found(splitter.shape(), ShapeEnum::Solid) {
        cells.push(Copy::new(&s, true)?.shape()?.clone());
    }
    Ok(compound(&cells))
}

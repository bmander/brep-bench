//! A spherical sector's rim chamfered by a distance and an angle: the part of the ball of radius
//! `radius` about the origin inside the cone of half angle `half_angle` about +z, its rim (where
//! the cone meets the ball) chamfered `distance` down the cone at `angle` to it, turned into the
//! sector. Its numbers from `BREP_BENCH_PARAMS`.
//!
//! The sector is its half section turned about z (the cone's line from the apex to the rim, the
//! ball's arc from the rim to the pole, the axis back down), and the rim is chamfered by
//! MakeChamfer's distance-angle chamfer measured on the cone, which builds the exact cone.

use crate::helpers::*;
use crate::Refusal;
use occt_fillet::MakeChamfer;
use occt_geom::Surface;
use occt_topo::brep::tool as bt;
use occt_topo::{Face, Shape};
use std::f64::consts::TAU;

pub fn build() -> Result<Shape, Refusal> {
    let radius = param_f64("radius", 5.0);
    let alpha = param_f64("half_angle", (4.0_f64 / 5.0).acos().to_degrees()).to_radians();
    let distance = param_f64("distance", 2.0);
    let angle = param_f64("angle", 45.0).to_radians();

    let rim = (radius * alpha.sin(), radius * alpha.cos());
    let sector = revolve_meridian(
        &[
            MeridianSeg::Line((0.0, 0.0), rim),
            MeridianSeg::Arc {
                center: (0.0, 0.0),
                radius,
                start: rim,
                end: (0.0, radius),
                ccw: true,
            },
            MeridianSeg::Line((0.0, radius), (0.0, 0.0)),
        ],
        TAU,
    )?;
    let cone = all_faces(&sector)
        .into_iter()
        .find(|f: &Face| matches!(bt::surface(f).0.as_deref(), Some(Surface::Cone(_))))
        .ok_or("the sector has no conical side")?;
    // the rim: the cone's edge farthest from its apex (its other edges are the seam and the apex)
    let edge = all_edges(cone.as_shape())
        .into_iter()
        .filter(|e| !bt::degenerated(e))
        .filter_map(|e| edge_midpoint(&e).map(|p| (p.distance(&occt_gp::gp::ORIGIN), e)))
        .filter(|(d, _)| (d - radius).abs() <= 1e-9 * radius)
        .map(|(_, e)| e)
        .next()
        .ok_or("the sector has no rim")?;
    let mut chamfer = MakeChamfer::new(sector);
    chamfer.add_da(distance, angle, &edge, &cone);
    chamfer.build();
    if !chamfer.is_done() {
        return Err(format!(
            "MakeChamfer could not chamfer the rim: {:?}",
            chamfer.last_error()
        )
        .into());
    }
    Ok(chamfer.shape()?.clone())
}

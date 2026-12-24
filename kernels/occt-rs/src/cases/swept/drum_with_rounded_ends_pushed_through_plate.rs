//! A slot punched by a drum with some of its ends rounded (parameterized via BREP_BENCH_PARAMS).

use crate::helpers::{box_corners, cylinder};
use crate::sweep::found;
use crate::Refusal;
use occt_fillet::MakeFillet;
use occt_geom::Curve;
use occt_gp::{Ax2, Pnt, Vec3, D};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::brep::tool as bt;
use occt_topo::{Edge, Shape, ShapeEnum};

fn param(name: &str, default: f64) -> f64 {
    let Ok(raw) = std::env::var("BREP_BENCH_PARAMS") else {
        return default;
    };
    let key = format!("\"{name}\"");
    let mut rest = raw.as_str();
    while let Some(pos) = rest.find(&key) {
        let after_key = rest[pos + key.len()..].trim_start();
        if let Some(after_colon) = after_key.strip_prefix(':') {
            let val_str = after_colon.trim_start();
            let end = val_str
                .find(|c: char| !(c.is_ascii_digit() || matches!(c, '+' | '-' | '.' | 'e' | 'E')))
                .unwrap_or(val_str.len());
            if let Ok(v) = val_str[..end].parse::<f64>() {
                return v;
            }
        }
        rest = &rest[pos + key.len()..];
    }
    default
}

fn rims_rounded(drum: &Shape, ends: &[f64], radius: f64) -> Result<Shape, Refusal> {
    if ends.is_empty() {
        return Ok(drum.clone());
    }
    let mut fillet = MakeFillet::new(drum.clone());
    for edge_s in found(drum, ShapeEnum::Edge) {
        let edge = Edge::from_shape_unchecked(edge_s);
        if let (Some(curve), loc, _, _) = bt::curve(&edge) {
            if let Curve::Circle(circ) = &*curve {
                let mut center = *circ.location();
                center.transform(loc.transformation());
                if ends
                    .iter()
                    .any(|&x| (center.x() - x).abs() < 1e-9 * (1.0 + x.abs()))
                {
                    fillet.add_radius(radius, &edge);
                }
            }
        }
    }
    if fillet.nb_contours() != ends.len() {
        return Err(Refusal(format!(
            "{} rims for {} ends",
            fillet.nb_contours(),
            ends.len()
        )));
    }
    fillet.build();
    if !fillet.is_done() {
        return Err(Refusal(format!(
            "MakeFillet could not round the drum's rim to {radius}, \
             the drum's own radius or under it"
        )));
    }
    Ok(fillet.shape()?.clone())
}

pub fn build() -> Result<Shape, Refusal> {
    let length = param("length", 20.0);
    let width = param("width", 10.0);
    let thickness = param("thickness", 4.0);
    let tilt = param("tilt", 0.0).to_radians();
    let radius = param("radius", 2.0);
    let span = param("span", 8.0);
    let rounded = (param("rounded", 0.0).round().max(0.0) as usize).min(2);
    let rim = radius - param("flat", 0.0);

    let along = (0.0, tilt.sin(), tilt.cos());
    let back = (thickness / 2.0 + 2.5 * radius) / along.2;
    let start = (length / 2.0 - span / 2.0, -back * along.1, -2.5 * radius);
    let drum = cylinder(
        Ax2::from_pnt_d(Pnt::new(start.0, start.1, start.2), D::X),
        radius,
        span,
    )?;
    let all_ends = [start.0 + span, start.0];
    let tool = rims_rounded(&drum, &all_ends[..rounded], rim)?;
    let travel = (thickness + 6.0 * radius) / along.2;
    let push = Vec3::new(travel * along.0, travel * along.1, travel * along.2);
    let plate = box_corners(
        Pnt::new(0.0, -width / 2.0, 0.0),
        Pnt::new(length, width / 2.0, thickness),
    )?;
    Ok(sweep_cut(&plate, &tool, &Motion::slide(push), 0.0, 1.0)?)
}

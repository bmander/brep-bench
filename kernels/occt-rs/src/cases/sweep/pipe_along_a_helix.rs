use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeWire};
use occt_brepbuilder2::brep_lib::build_curve3d;
use occt_brepfill::api::MakePipeShell;
use occt_geom::geom2d::{Curve2d, HCurve2d, Line2d};
use occt_geom::{CylindricalSurface, GeomCurve, HSurface, Shape as Continuity, Surface};
use occt_gp::{gp, Ax2, Ax3, Dir, Dir2d, Pnt2d};
use occt_topo::brep::tool as bt;
use occt_topo::{Edge, Shape};
use std::f64::consts::TAU;
use std::sync::Arc;

fn param_f64(key: &str, default: f64) -> f64 {
    let Ok(raw) = std::env::var("BREP_BENCH_PARAMS") else {
        return default;
    };
    let needle = format!("\"{key}\"");
    let mut rest = raw.as_str();
    while let Some(pos) = rest.find(&needle) {
        let after = rest[pos + needle.len()..].trim_start();
        if let Some(after_colon) = after.strip_prefix(':') {
            let val_str = after_colon.trim_start();
            let end = val_str
                .find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e' | 'E')))
                .unwrap_or(val_str.len());
            if let Ok(v) = val_str[..end].parse::<f64>() {
                return v;
            }
        }
        rest = &rest[pos + needle.len()..];
    }
    default
}

fn helix(radius: f64, pitch: f64, turns: f64) -> Result<Edge, Refusal> {
    let cyl: HSurface = Arc::new(Surface::Cylinder(CylindricalSurface::new(
        Ax3::from_ax2(&gp::XOY),
        radius,
    )?));
    let line: HCurve2d = Arc::new(Curve2d::Line(Line2d::from_pnt_dir(
        Pnt2d::new(0.0, 0.0),
        Dir2d::new(TAU, pitch)?,
    )));
    let length = turns * TAU.hypot(pitch);
    let edge = MakeEdge::pcurve_params(&line, &cyl, 0.0, length)?
        .edge()?
        .clone();
    let max_seg = ((turns.ceil().max(1.0)) as i32 * 10).max(0);
    build_curve3d(&edge, 1e-9, Continuity::C1, 14, if turns > 10.0 { max_seg } else { 0 })?;
    Ok(edge)
}

pub fn build() -> Result<Shape, Refusal> {
    let radius = param_f64("radius", 10.0);
    let pitch = param_f64("pitch", 5.0);
    let turns = param_f64("turns", 3.0);
    let section_r = param_f64("section", 1.0);

    let path = helix(radius, pitch, turns)?;
    let (Some(c3d), _, first, _) = bt::curve(&path) else {
        return Err("helix edge has no 3D curve".into());
    };
    let d1 = c3d.d1(first)?;
    let section = circle_wire(Ax2::from_pnt_dir(d1.p, Dir::from_vec(d1.d1)?), section_r)?;

    let spine = MakeWire::from_edges(&[path])?.wire()?.clone();
    let mut pipe = MakePipeShell::new(&spine);
    // the fit's error goes into the volume over the section, so it is asked for in the section's size,
    // but no finer than the coordinates can carry
    let reach = (radius + section_r).max(pitch * turns);
    let tol = (1e-8 * section_r).max(1e-12 * reach);
    pipe.set_tolerance(tol, tol, 1e-6);
    pipe.set_mode_frenet(true)?;
    pipe.add(section.as_shape(), false, false)?;
    pipe.build()?;
    if !pipe.is_done() {
        return Err("MakePipeShell could not sweep the circle along the helix".into());
    }
    if !pipe.make_solid()? {
        return Err("the swept pipe did not close into a solid".into());
    }
    Ok(pipe.shape().clone())
}

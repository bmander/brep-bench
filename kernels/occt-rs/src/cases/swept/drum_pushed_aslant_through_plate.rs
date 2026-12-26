//! A slot punched by a drum pushed aslant (parameterized via BREP_BENCH_PARAMS).

use crate::helpers::{box_corners, cylinder};
use crate::Refusal;
use occt_gp::{Ax2, Pnt, Vec3, D};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;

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

pub fn build() -> Result<Shape, Refusal> {
    let length = param("length", 20.0);
    let width = param("width", 10.0);
    let thickness = param("thickness", 4.0);
    let lean = param("lean", 90.0).to_radians();
    let tilt = param("tilt", 0.0).to_radians();
    let radius = param("radius", 2.0);
    let span = param("span", 8.0);

    let along = (lean.cos(), lean.sin() * tilt.sin(), lean.sin() * tilt.cos());
    let back = (thickness / 2.0 + 2.5 * radius) / along.2;
    let start = (
        length / 2.0 - span / 2.0 - back * along.0,
        -back * along.1,
        -2.5 * radius,
    );
    let drum = cylinder(
        Ax2::from_pnt_d(Pnt::new(start.0, start.1, start.2), D::X),
        radius,
        span,
    )?;
    let travel = (thickness + 6.0 * radius) / along.2;
    let push = Vec3::new(travel * along.0, travel * along.1, travel * along.2);
    let plate = box_corners(
        Pnt::new(0.0, -width / 2.0, 0.0),
        Pnt::new(length, width / 2.0, thickness),
    )?;
    Ok(sweep_cut(&plate, &drum, &Motion::slide(push), 0.0, 1.0)?)
}

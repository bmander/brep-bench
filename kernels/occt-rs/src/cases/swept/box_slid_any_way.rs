//! A box slid any way (parameterized via BREP_BENCH_PARAMS).

use crate::helpers::box_corners;
use crate::Refusal;
use occt_gp::{Pnt, Vec3};
use occt_solidsweep::{sweep_solid, Motion};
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
    let length = param("length", 10.0);
    let width = param("width", 6.0);
    let height = param("height", 4.0);
    let distance = param("distance", 98.0_f64.sqrt());
    let lean = param("lean", (3.0 / 98.0_f64.sqrt()).acos().to_degrees()).to_radians();
    let turn = param("turn", (5.0_f64 / 8.0).atan().to_degrees()).to_radians();
    let slide = Vec3::new(
        distance * lean.sin() * turn.cos(),
        distance * lean.sin() * turn.sin(),
        distance * lean.cos(),
    );
    let start = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(length, width, height))?;
    Ok(sweep_solid(&start, &Motion::slide(slide), 0.0, 1.0)?)
}

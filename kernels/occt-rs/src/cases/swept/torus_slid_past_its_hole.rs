//! A ring torus slid in its plane until every section fills in (parameterized via
//! BREP_BENCH_PARAMS).

use crate::helpers::torus;
use crate::Refusal;
use occt_gp::{Ax2, Dir, Pnt, Vec3};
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

/// The torus about z through the origin, slid along +x by the travel: every line along the slide
/// through its hole meets the tube twice, and the solid sweep fills the hole.
pub fn build() -> Result<Shape, Refusal> {
    let major = param("major", 10.0);
    let minor = param("minor", 3.0);
    let travel = param("travel", 24.0);
    let ring = torus(Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, 0.0), Dir::DZ), major, minor)?;
    Ok(sweep_solid(
        &ring,
        &Motion::slide(Vec3::new(travel, 0.0, 0.0)),
        0.0,
        1.0,
    )?)
}

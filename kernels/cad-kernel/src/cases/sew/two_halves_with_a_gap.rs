//! Two open halves of a 10-cube, sewn at a tolerance of 1e-6.
use cad_kernel::build::block;
use cad_kernel::sew::{parts, sewn};
use cad_kernel::topo::{Brep, FaceId};
use cad_kernel::Kind;

use crate::declined;
use crate::params::param;

pub fn build() -> Result<Brep, String> {
    sew_halves(param("gap", 5e-7))
}

pub(super) fn sew_halves(gap: f64) -> Result<Brep, String> {
    const TOL: f64 = 1e-6;
    let left_end = 5.0 - gap / 2.0;
    let right_end = 5.0 + gap / 2.0;
    let left = block([0.0, 0.0, 0.0], [left_end, 10.0, 10.0])?;
    let right = block([right_end, 0.0, 0.0], [10.0, 10.0, 10.0])?;
    let open = |half: &Brep, end: f64| {
        let faces: Vec<_> = half.faces().iter().enumerate().filter_map(|(i, face)| {
            let p = face.surface.point([0.0, 0.0]);
            let interface = (p[0] - end).abs() < TOL && face.surface.gradient(p)[0].abs() > 0.5;
            (!interface).then_some(FaceId::new(i))
        }).collect();
        half.sub(&faces)
    };
    let body = sewn(&[open(&left, left_end), open(&right, right_end)], TOL)
        .map_err(|e| {
            if e.kind == Kind::Open {
                declined::open();
            }
            format!("the halves are {gap} apart and did not sew: {e}")
        })?;
    let count = parts(&body).len();
    if count != 1 {
        declined::open();
        return Err(format!("the halves are {gap} apart and did not sew: {count} shells"));
    }
    Ok(body)
}

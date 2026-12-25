//! A hypoid gear's tooth space cut by its pinion.
//!
//! occt-envelope's `cut_revolved_blank`: the pinion's tooth is the straight bevel case's frustum
//! of a pyramid turned by φ about the gear's axis (a convex polyhedron), swept by the sheets of
//! its faces, edges and corners that reach the blank under the two turns about skew axes (see
//! `straight_bevel_gear_cut_by_its_pinion.rs`).

use crate::Refusal;
use occt_envelope::poly::{Polyhedron, RevolvedBlank};
use occt_envelope::{cut_revolved_blank, CompoundMotion};
use occt_topo::Shape;
use std::f64::consts::PI;

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn mul(a: [f64; 3], k: f64) -> [f64; 3] {
    [a[0] * k, a[1] * k, a[2] * k]
}

pub fn build() -> Result<Shape, Refusal> {
    let r5 = 5f64.sqrt();
    let g = [2.0 / r5, 0.0, 1.0 / r5];
    let d = [-1.0 / r5, 0.0, 2.0 / r5];
    let y = [0.0, 1.0, 0.0];
    let s_out = 15.0 * r5;
    let at = |s: f64, u: f64| add(mul(g, s), mul(d, u));
    let corners = [at(s_out, -2.0), at(s_out, 6.0), at(s_out - 10.0, 6.0), at(s_out - 10.0, -2.0 * (s_out - 10.0) / s_out)];
    let blank = RevolvedBlank { profile: corners.iter().map(|c| [c[0], c[2]]).collect() };
    // the straight bevel case's tooth, turned by φ about z
    let phi = (24.0 / (75.0 - 5.0 * r5)).asin();
    let turn = |p: [f64; 3]| [phi.cos() * p[0] - phi.sin() * p[1], phi.sin() * p[0] + phi.cos() * p[1], p[2]];
    let p = mul(g, s_out);
    let tan = 20f64.to_radians().tan();
    let trapezoid: Vec<[f64; 3]> = [(2.5, -1.0), (2.5, 1.0), (-2.5, 1.0), (-2.5, -1.0)]
        .iter()
        .map(|&(u, sw)| add(add(p, mul(d, u)), mul(y, sw * (PI / 2.0 - u * tan))))
        .collect();
    let ray = |c: [f64; 3], s: f64| turn(mul(c, s / s_out));
    let near: Vec<[f64; 3]> = trapezoid.iter().map(|&c| ray(c, s_out - 12.0)).collect();
    let far: Vec<[f64; 3]> = trapezoid.iter().map(|&c| ray(c, s_out + 2.0)).collect();
    let mut loops = vec![near.clone(), far.clone()];
    for i in 0..4 {
        let j = (i + 1) % 4;
        loops.push(vec![near[i], near[j], far[j], far[i]]);
    }
    let tooth = Polyhedron::from_loops(&loops).map_err(|e| Refusal(format!("the tooth: {e}")))?;
    // seen from the blank: turned by t about the pinion's axis (through (0, 12, 0) along x),
    // then by 7t/15 about z
    let motion = CompoundMotion::new().turn([0.0, 12.0, 0.0], [1.0, 0.0, 0.0], 1.0).turn([0.0; 3], [0.0, 0.0, 1.0], 7.0 / 15.0);
    let a = 70f64.to_radians();
    Ok(cut_revolved_blank(&blank, &tooth, &motion, -a, a)?)
}
